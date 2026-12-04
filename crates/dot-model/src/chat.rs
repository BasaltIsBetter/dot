use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use dot_api::{
    Cancellation, Chat, Compactor, Credential, Instructions, LoadedSkill, Memory, Neighbours,
    Permissions, Prompt, Reading, Recalled, Reply, ReplyError, ReplyEvent, SkillCatalog, Summaries,
    Toolbox, Tuning,
};
use dot_process::LoginPath;
use serde::Serialize;
use serde_json::Value;

use crate::claude_code::{ClaudeCodeChat, Kept, Listings};
use crate::messages::{Authorization, Hands, MessagesChat};
use crate::neighbours::Visit;

const MEMORY_FORMAT: u64 = 1;
const FORMAT: &str = "format";
const CLAUDE_CODE: &str = "claude-code";

/// [`Chat`] with Claude for one window, through the Messages API or through Claude Code.
///
/// The way depends on the credential of each reply: an API key or an account's access token
/// goes to the Messages API, which streams thinking summaries along with the answer; a Claude
/// plan goes through Claude Code, which keeps the conversation itself. Every reply uses the
/// model, the effort and the summaries of the latest [`Tuning`]. Images go along with the text,
/// the same way both ways.
///
/// Claude works in the folder of `toolbox` both ways. Through the Messages API it has `toolbox`'s
/// tools (files, commands, file and text search) and Anthropic's web search and web fetch;
/// through Claude Code, Claude Code's own tools, settings, skills, agents and MCP servers, as in
/// the user's terminal. Both ways, what writes, runs a command or leaves the folder goes through
/// the reply's [`Permissions`] first.
///
/// Through Claude Code, the [`Tuning`] says which of the user's skills and agents Claude is told
/// of, since each one it is told of is read again with every request. [`Chat::skill_catalog`]
/// asks Claude Code which skills Dot may load or hide. [`Chat::load_skill`] loads one into the
/// conversation, as if the user had typed `/name`: at the next prompt, a note after it asks
/// Claude to load the skill with Claude Code's Skill tool before it answers, and Dot follows what
/// Claude Code loads. A summary that Claude Code makes in another launch than the one that loaded
/// a skill leaves the skill out, and the next prompt loads it again; a skill Claude Code does not
/// offer any more is left out of the note. With
/// [`Listing::WhenNamed`](dot_api::Listing::WhenNamed), before each prompt Dot asks Claude Code
/// which skills and agents it has, then has it hide all of them but those a prompt of the
/// conversation named: `/name` for a skill, `@name` for an agent of Claude Code, an agent that
/// lives in a container, or a skill, in that order. Claude Code's own agents (`general-purpose`,
/// `Explore`, `Plan`) and Dot's stay listed; a skill of a plugin, which Claude Code does not let
/// Dot hide, is listed by its name alone. The prompt reaches Claude Code with `@name` written its
/// own way: `@agent-name` for an agent, `/name` for a skill the user may type. A name stays
/// listed until the conversation starts over, after a restart too; a skill or agent hidden later
/// in a conversation stays in what Claude already read. Code spans and fenced blocks name
/// nothing, nor does what Dot adds after the prompt. When Claude Code does not answer within 20
/// seconds, the prompt goes as it was typed, with everything listed.
///
/// What a command prints is shortened once before Claude reads it, both ways, because every
/// token of an output is read again with each later request: through the Messages API by the
/// [`Compactor`], along with what Dot's own searches find; through Claude Code by Dot's stand-in
/// for its shell, which is told the [`Tuning`]'s compaction in
/// [`COMPACTION_VARIABLE`](dot_api::COMPACTION_VARIABLE).
///
/// [`Chat::remember`] writes what the conversation needs to go on after Dot restarts, and
/// [`Chat::recall`] reads it back: through Claude Code, the identifier of its session (Claude
/// Code keeps the conversation itself), what it has billed so far and what Dot measured to decide
/// summaries; through the Messages API, the whole conversation as Claude reads it, images
/// included. A conversation recalled through the Messages API is checked first: a list of
/// messages that the user opens, or nothing.
pub struct ClaudeChat<T, C> {
    toolbox: T,
    compactor: C,
    neighbours: Option<Box<dyn Neighbours>>,
    messages: MessagesChat,
    claude_code: ClaudeCodeChat,
}

#[derive(Serialize)]
struct Header<'a> {
    format: u64,
    #[serde(rename = "claude-code")]
    claude_code: Kept<'a>,
}

impl<T: Toolbox, C: Compactor> ClaudeChat<T, C> {
    /// Creates the conversation, without touching the network, the disk or Claude Code yet.
    ///
    /// `tuning` says which model writes the replies, how much it thinks first, when the
    /// conversation is summarized, how outputs are shortened and which skills and agents Claude
    /// is told of through Claude Code, until [`Chat::tune`] changes it. `claude_code` is the path
    /// of Claude Code's `claude` program, `None` when it is not installed. `workspace` is a
    /// folder of Dot's own; when `toolbox` has no folder, Claude Code runs in its `scratch`
    /// folder, empty and created at the first reply that needs it, never in `workspace` itself,
    /// where Dot keeps what Claude must not read or change unasked. `shell` is the path of Dot's
    /// stand-in for the shell of Claude Code's commands, which shortens what they print; without
    /// it they print as they are. `toolbox` runs Claude's tools through the Messages API and
    /// tells both ways which folder Claude works in. `compactor` shortens what Claude reads from
    /// commands and searches.
    #[must_use]
    pub fn new(
        tuning: Tuning,
        claude_code: Option<PathBuf>,
        workspace: Option<PathBuf>,
        shell: Option<PathBuf>,
        toolbox: T,
        mut compactor: C,
    ) -> Self {
        compactor.tune(tuning.compaction);
        Self {
            toolbox,
            compactor,
            neighbours: None,
            messages: MessagesChat::new(tuning.model, tuning.effort),
            claude_code: ClaudeCodeChat::new(
                tuning.model,
                tuning.effort,
                claude_code,
                workspace,
                shell,
            )
            .summarizing(tuning.summaries)
            .compacting(tuning.compaction)
            .listing(Listings::of(&tuning)),
        }
    }

    /// Sets the most Dot may do about summaries through Claude Code, whatever the [`Tuning`]
    /// asks: [`Summaries::LeftToClaude`] when the user set them in Claude Code's own settings,
    /// [`Summaries::WhenTheyPay`] unless this is called.
    ///
    /// With [`Summaries::WhenTheyPay`] tuned and allowed, Dot hands Claude Code, at each
    /// prompt, the size beyond which it summarizes the conversation. Dot works it out from what
    /// the conversation has shown so far: what Claude read with each request, what a summary
    /// leaves and has the next request write, and the prices of the model. Nothing is handed
    /// over during the first ten requests of a conversation, nor a size below Claude Code's
    /// minimum of 100,000 tokens.
    #[must_use]
    pub fn summaries_allowed(mut self, allowed: Summaries) -> Self {
        self.claude_code = self.claude_code.allowing(allowed);
        self
    }

    /// Chooses who reads the project through Claude Code when Claude only has to find or
    /// understand something; Claude itself unless this is called.
    ///
    /// With [`Reading::ByACheaperAgent`], Dot hands Claude Code one more agent for this
    /// conversation, `dot-reader`, which reads on a smaller model and reports, and tells Claude
    /// when to use it. The agents the user installed stay as they are.
    #[must_use]
    pub fn reading(mut self, reading: Reading) -> Self {
        self.claude_code = self.claude_code.reading(reading);
        self
    }

    /// Chooses how the project's `CLAUDE.md` reaches Claude through Claude Code; loaded by
    /// Claude Code unless this is called.
    ///
    /// With [`Instructions::HandedByDot`], Dot reads the `CLAUDE.md` of the folder Claude works
    /// in at each prompt, hands it over word for word in the system prompt, keeps Claude Code
    /// from loading that one file again, and has each sub-agent told to read it. The file is
    /// left to Claude Code when it is larger than 256 KiB (120 KiB on Linux), is not plain UTF-8 text, is a
    /// symbolic link, imports another file with `@`, or sits at a path that a pattern or a
    /// shell would misread. Every other instruction file is loaded by Claude Code as before.
    #[must_use]
    pub fn instructions(mut self, instructions: Instructions) -> Self {
        self.claude_code = self.claude_code.instructions(instructions);
        self
    }

    /// Lets Claude call, through Claude Code, the agents that live in containers; none unless this
    /// is called.
    ///
    /// `program` is the path of Dot's `dot-agents`, which Claude Code starts as one more MCP server
    /// for the folder Claude works in; `described_in` is the folder where the user describes the
    /// agents. The MCP servers the user installed stay as they are. Unless the [`Tuning`] lists
    /// every agent, the server comes along only from the first prompt whose `@name` is that of a
    /// file `name.json` of `described_in`, to the end of the conversation.
    #[must_use]
    pub fn agents(mut self, program: PathBuf, described_in: PathBuf) -> Self {
        self.claude_code = self.claude_code.agents(program, described_in);
        self
    }

    /// Tells where the user's home is: through Claude Code, the settings a project brings along
    /// are looked for in the folder Claude works in and in each folder above it, up to `home`
    /// left out, whose settings are the user's own; up to the root of the disk unless this is
    /// called.
    ///
    /// Before each launch of Claude Code, Dot looks there for Claude Code settings, MCP servers,
    /// skills, agents and commands, which Claude Code would load and which can run programs as
    /// soon as it starts. When it finds some, it asks `permissions` first
    /// ([`Action::TrustProject`](dot_api::Action::TrustProject)), even when every action is
    /// allowed without asking: refused, Claude Code starts with the user's settings only, and
    /// Dot hands it the project's `CLAUDE.md` itself. The answer holds for this folder until
    /// what it brings along changes or [`Chat::reset`] is called.
    #[must_use]
    pub fn home(mut self, home: PathBuf) -> Self {
        self.claude_code = self.claude_code.home(home);
        self
    }

    /// Lets this conversation meet the other sessions of the window through `neighbours`; alone
    /// unless this is called.
    ///
    /// Both ways, Claude then gets Dot's `message_session` tool, which leaves a message for
    /// another session, and a note after the prompt whenever the other sessions at work in the
    /// same project changed since the previous reply, with the messages left for it, which the
    /// reply also shows. Dot refuses to write a file another session changed since Claude last
    /// read it, and tells Claude why: Claude reads it again before changing it.
    #[must_use]
    pub fn among(mut self, neighbours: impl Neighbours + 'static) -> Self {
        self.neighbours = Some(Box::new(neighbours));
        self
    }

    /// Has Claude Code, and the commands it runs, find programs where the user's login shell
    /// finds them, as in a terminal; in Dot's own `PATH` unless this is called.
    ///
    /// The shell runs before the first launch of Claude Code that needs it, unless the caller
    /// has read `login_path` already. Commands through the Messages API run in `toolbox`, which
    /// is given its own.
    #[must_use]
    pub fn login_path(mut self, login_path: LoginPath) -> Self {
        self.claude_code = self.claude_code.login_path(login_path);
        self
    }
}

impl<T: Toolbox, C: Compactor> Chat for ClaudeChat<T, C> {
    fn reply(
        &mut self,
        mut prompt: Prompt,
        credential: &Credential,
        cancellation: &Cancellation,
        permissions: &dyn Permissions,
        on_event: &mut dyn FnMut(ReplyEvent),
    ) -> Result<Reply, ReplyError> {
        let neighbours = self.neighbours.as_deref();
        let folder = self.toolbox.folder();
        let typed = prompt.text.len();
        let mut visit = neighbours
            .map(|neighbours| Visit::begin(neighbours, folder, &mut prompt, &mut *on_event));
        let on_event = &mut |event: ReplyEvent| {
            if let Some(visit) = visit.as_mut() {
                visit.notice(&event);
            }
            on_event(event);
        };
        let mut hands = Hands {
            toolbox: &mut self.toolbox,
            permissions,
            cancellation,
            compactor: &self.compactor,
            neighbours,
        };
        let authorization = match credential {
            Credential::ApiKey(key) => Authorization::ApiKey(key),
            Credential::AccessToken(token) => Authorization::Bearer(token),
            Credential::ClaudeCode => {
                return self.claude_code.reply((prompt, typed), &hands, on_event);
            }
        };
        self.messages
            .reply(prompt, authorization, &mut hands, on_event)
    }

    fn reset(&mut self) {
        self.messages.reset();
        self.claude_code.reset();
        if let Some(neighbours) = &self.neighbours {
            neighbours.reset();
        }
    }

    fn tune(&mut self, tuning: Tuning) {
        self.messages.tune(tuning.model, tuning.effort);
        self.claude_code.tune(tuning);
        self.compactor.tune(tuning.compaction);
    }

    fn settle(&mut self, cancellation: &Cancellation) {
        self.claude_code.settle(self.toolbox.folder(), cancellation);
    }

    fn remember(&self) -> io::Result<Memory<'_>> {
        let header = Header {
            format: MEMORY_FORMAT,
            claude_code: self.claude_code.kept(),
        };
        Ok(Memory {
            state: serde_json::to_vec(&header)?,
            history: self.messages.history(),
            round: self.messages.round(),
        })
    }

    fn recall(&mut self, memory: Recalled) {
        self.reset();
        let Ok(header) = serde_json::from_slice::<Value>(&memory.state) else {
            return;
        };
        if header.get(FORMAT).and_then(Value::as_u64) != Some(MEMORY_FORMAT) {
            return;
        }
        if let Some(kept) = header.get(CLAUDE_CODE) {
            self.claude_code.take_up(kept);
        }
        self.messages.take_up(memory.history);
    }

    fn skill_catalog(&self) -> Option<Arc<dyn SkillCatalog>> {
        Some(Arc::new(self.claude_code.catalog(self.toolbox.folder())))
    }

    fn load_skill(&mut self, name: &str, loaded: bool) {
        self.claude_code.load_skill(name, loaded);
    }

    fn loaded_skills(&self) -> Vec<LoadedSkill> {
        self.claude_code.loaded_skills()
    }
}

#[cfg(test)]
#[path = "../../../tests/dot-model/chat.rs"]
mod tests;
