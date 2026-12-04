mod catalog;
mod control;
mod error;
mod launch;
mod listen;
mod listing;
mod loading;
mod memory;

#[cfg(feature = "bench")]
pub(crate) use self::listen::{Incoming, Listener as BenchListener, QUEUED, read_lines};
#[cfg(feature = "bench")]
pub(crate) use self::loading::InContext as BenchInContext;
#[cfg(feature = "bench")]
pub(crate) use self::output::parse;
#[cfg(feature = "bench")]
pub(crate) use self::prompt_id::PromptId as BenchPromptId;
mod output;
mod project;
mod prompt_id;
mod summary;
mod tools;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use dot_api::{
    Effort, Instructions, Listing, Model, OutputCompaction, Prompt, Reading, Reply, ReplyError,
    ReplyEvent, ReplyFailure, Summaries, Toolbox, Tuning,
};
use dot_process::{LiveOutputs, LoginPath};

use crate::claude_code::error::{ClaudeCodeError, failed, no_result};
use crate::claude_code::launch::{
    AgentServer, Handed, Options, Running, SessionId, command, handed, servers,
};
use crate::claude_code::listen::{Asking, Heard, Listened, Listener, live_outputs};
use crate::claude_code::listing::{Named, Opening, names_a_container};
use crate::claude_code::loading::InContext;
use crate::claude_code::output::Compaction;
use crate::claude_code::project::{Sources, Trust};
use crate::claude_code::prompt_id::PromptId;
use crate::context::Ledger;
use crate::messages::Hands;
use crate::pricing;

pub use self::launch::summaries_for;
pub(crate) use self::listing::Listings;
pub(crate) use self::memory::Kept;

pub(crate) const EXIT_GRACE: Duration = Duration::from_secs(5);
pub(crate) const NEW_LINE: &[u8] = b"\n";
const SCRATCH: &str = "scratch";

pub(crate) struct ClaudeCodeChat {
    program: Option<PathBuf>,
    workspace: Option<PathBuf>,
    shell: Option<PathBuf>,
    login_path: LoginPath,
    model: Model,
    effort: Effort,
    summaries: Summaries,
    allowed: Summaries,
    compaction: OutputCompaction,
    reading: Reading,
    instructions: Instructions,
    agents: Option<AgentServer>,
    trust: Trust,
    listings: Listings,
    named: Named,
    in_context: InContext,
    session: Option<SessionId>,
    ledger: Ledger,
    unannounced: Option<Compaction>,
    billed: u64,
}

impl ClaudeCodeChat {
    pub(crate) fn new(
        model: Model,
        effort: Effort,
        program: Option<PathBuf>,
        workspace: Option<PathBuf>,
        shell: Option<PathBuf>,
    ) -> Self {
        Self {
            program,
            workspace,
            shell,
            login_path: LoginPath::default(),
            model,
            effort,
            summaries: Summaries::LeftToClaude,
            allowed: Summaries::WhenTheyPay,
            compaction: OutputCompaction::FULL,
            reading: Reading::ByClaude,
            instructions: Instructions::LoadedByClaudeCode,
            agents: None,
            trust: Trust::default(),
            listings: Listings::ALWAYS,
            named: Named::default(),
            in_context: InContext::default(),
            session: None,
            ledger: Ledger::NOTHING_YET,
            unannounced: None,
            billed: 0,
        }
    }

    pub(crate) const fn reading(mut self, reading: Reading) -> Self {
        self.reading = reading;
        self
    }

    pub(crate) const fn instructions(mut self, instructions: Instructions) -> Self {
        self.instructions = instructions;
        self
    }

    pub(crate) fn agents(mut self, program: PathBuf, described_in: PathBuf) -> Self {
        self.agents = Some(AgentServer {
            program,
            described_in,
        });
        self
    }

    pub(crate) fn home(mut self, home: PathBuf) -> Self {
        self.trust = Trust::new(Some(home));
        self
    }

    pub(crate) const fn listing(mut self, listings: Listings) -> Self {
        self.listings = listings;
        self
    }

    pub(crate) const fn summarizing(mut self, summaries: Summaries) -> Self {
        self.summaries = summaries;
        self
    }

    pub(crate) const fn compacting(mut self, compaction: OutputCompaction) -> Self {
        self.compaction = compaction;
        self
    }

    pub(crate) const fn allowing(mut self, allowed: Summaries) -> Self {
        self.allowed = allowed;
        self
    }

    pub(crate) const fn tune(&mut self, tuning: Tuning) {
        self.model = tuning.model;
        self.effort = tuning.effort;
        self.summaries = tuning.summaries;
        self.compaction = tuning.compaction;
        self.listings = Listings::of(&tuning);
    }

    const fn summaries(&self) -> Summaries {
        self.summaries.within(self.allowed)
    }

    pub(crate) fn login_path(mut self, login_path: LoginPath) -> Self {
        self.login_path = login_path;
        self
    }

    pub(crate) fn reply<T: Toolbox>(
        &mut self,
        (prompt, typed): (Prompt, usize),
        hands: &Hands<'_, T>,
        on_event: &mut dyn FnMut(ReplyEvent),
    ) -> Result<Reply, ReplyError> {
        self.announce_summary(on_event);
        let cancellation = hands.cancellation;
        let program = self
            .program
            .as_deref()
            .ok_or_else(|| failed(ClaudeCodeError::Missing))?;
        let folder = self.folder(hands.toolbox.folder())?;
        let folder = folder.as_path();
        let sources = self.trust.sources(folder, hands.permissions, cancellation);
        if cancellation.is_cancelled() {
            return Err(ReplyError::new(ReplyFailure::Stopped));
        }

        let live = self
            .shell
            .as_ref()
            .and_then(|_| live_outputs(self.workspace.as_deref()));
        let handed = self.handed(folder, sources);
        let typed_text = prompt.text.get(..typed).unwrap_or_default();
        let agents = self.agents_of(hands.toolbox.folder(), typed_text);
        let servers = servers(agents, true);
        let told = (handed.as_ref(), servers.as_deref());
        let options = self.options(told, sources, self.summary_window(), live.as_ref());
        let launch = command(program, folder, self.model.id, self.effort, options);
        let (running, pipes) = Running::start(launch, cancellation).map_err(failed)?;

        let mut stdin = pipes.stdin;
        let containers = self.agents.as_ref();
        let describes = |name: &str| containers.is_some_and(|server| server.describes(name));
        let prompt_id = PromptId::fresh();
        let asking = Asking {
            prompt,
            typed,
            id: &prompt_id,
            opening: Opening {
                listings: self.listings,
                named: &mut self.named,
                describes: &describes,
            },
        };
        let Listened {
            heard,
            status,
            handed,
        } = Listener {
            session: &mut self.session,
            ledger: &mut self.ledger,
            in_context: &mut self.in_context,
            stdin: &mut stdin,
            hands,
            on_event,
        }
        .listen_to(pipes.stdout, live.as_ref(), &running, asking);
        let status = status.map_err(failed)?;
        if cancellation.is_cancelled() {
            let spent = heard
                .as_ref()
                .map_or_else(|_| Reply::default(), |heard| self.spent_by(heard));
            return Err(ReplyError::new(ReplyFailure::Stopped).with_spent(spent));
        }

        let heard = heard.map_err(failed)?;
        let spent = self.spent_by(&heard);
        let Some(outcome) = &heard.outcome else {
            if !heard.understood_a_line {
                self.forget_the_session();
            }
            let stopped = no_result(status, &running.said());
            let error = match handed {
                Err(lost) if !stopped.says_why() => failed(lost),
                _ => failed(stopped),
            };
            return Err(error.with_spent(spent));
        };
        if let Some(failure) = outcome.failure() {
            return Err(ReplyError::new(failure).with_spent(spent));
        }
        if heard.turn.is_declined() {
            return Err(ReplyError::new(ReplyFailure::Declined).with_spent(spent));
        }
        Ok(spent)
    }

    pub(crate) fn reset(&mut self) {
        self.forget_the_session();
        self.named = Named::default();
        self.trust.forget();
    }

    fn forget_the_session(&mut self) {
        self.session = None;
        self.ledger = Ledger::NOTHING_YET;
        self.unannounced = None;
        self.billed = 0;
        self.in_context.clear();
        self.named = self.named.only_loaded();
    }

    fn options<'a>(
        &'a self,
        (handed, servers): (Option<&'a Handed>, Option<&'a str>),
        sources: Sources,
        summary_window: Option<u64>,
        live: Option<&'a LiveOutputs>,
    ) -> Options<'a> {
        Options {
            session: self.session.as_ref(),
            shell: self.shell.as_deref(),
            compaction: self.compaction,
            live: live.map(LiveOutputs::address),
            path: self.login_path.read(),
            summary_window,
            reading: self.reading,
            instructions: handed,
            servers,
            sources,
        }
    }

    /// Agents work in the user's project, never in Dot's own folder.
    fn agents_of(&self, project: Option<&Path>, typed: &str) -> Option<serde_json::Value> {
        let server = self.agents.as_ref()?;
        let wanted = self.listings.agents == Listing::Always
            || self.named.containers
            || names_a_container(typed, &|name| server.describes(name));
        wanted.then(|| server.configuration(project?)).flatten()
    }

    fn handed(&self, folder: &Path, sources: Sources) -> Option<Handed> {
        match (self.instructions, sources) {
            (Instructions::LoadedByClaudeCode, Sources::All) => None,
            (Instructions::HandedByDot, _) | (_, Sources::UserOnly) => handed(folder),
        }
    }

    fn spent_by(&mut self, heard: &Heard<'_>) -> Reply {
        let mut spent = heard.spent();
        if heard.outcome.is_some() {
            spent.cost = pricing::billed_since(&mut self.billed, spent.cost);
        }
        spent
    }
}

impl ClaudeCodeChat {
    fn folder(&self, project: Option<&Path>) -> Result<PathBuf, ReplyError> {
        if let Some(project) = project {
            return Ok(project.to_path_buf());
        }
        let scratch = scratch(self.workspace.as_deref())
            .ok_or_else(|| failed(ClaudeCodeError::NoWorkspace))?;
        fs::create_dir_all(&scratch).map_err(failed)?;
        Ok(scratch)
    }
}

pub(crate) fn scratch(workspace: Option<&Path>) -> Option<PathBuf> {
    workspace.map(|workspace| workspace.join(SCRATCH))
}

#[cfg(test)]
#[path = "../../../../tests/dot-model/claude_code/mod.rs"]
pub(crate) mod tests;
