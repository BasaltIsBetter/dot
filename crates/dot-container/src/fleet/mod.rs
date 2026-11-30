mod answer;
mod arguments;
mod call;
mod project;

use std::process::Stdio;
use std::time::Duration;

use dot_api::Cancellation;

use self::arguments::{AGENT_LABEL, FINGERPRINT_LABEL, FOLDER_LABEL, Owner, Site};
use crate::engine::{Engine, EngineError};
use crate::spec::{Access, AgentName, AgentSpec};

pub use self::answer::{Answer, CallEvent};
pub use self::call::Call;
pub use self::project::{Project, ProjectError};

const QUICK: Duration = Duration::from_secs(30);
const CREATE: Duration = Duration::from_mins(15);
const STOP: Duration = Duration::from_mins(1);
const RUNNING: &str = "running";
const ABSENT: [&str; 5] = [
    "no such container",
    "no such object",
    "no such image",
    "no container with",
    "image not known",
];
const FIELD: char = '\t';

/// The containers the agents live in.
#[derive(Clone, Debug)]
pub struct Fleet {
    engine: Engine,
    owner: Owner,
}

/// A container of the fleet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// Its name, as the engine knows it.
    pub container: String,
    /// Its state, in the engine's words: `running`, `exited`…
    pub state: String,
    /// The agent that lives in it.
    pub agent: String,
    /// The project it works in.
    pub folder: String,
}

/// Why an agent did not answer.
#[derive(Debug, thiserror::Error)]
pub enum CallError {
    /// The engine did not do what it was asked.
    #[error(transparent)]
    Engine(#[from] EngineError),
    /// The container was made from another description of the agent, or before what the project
    /// protects changed, and it still runs: it is replaced once it sleeps, which it does a
    /// minute after the last call.
    #[error(
        "{0} was described differently when its container was created, and the container still runs: call it again once it sleeps, or put it to sleep first with `dot-agents stop {0}`"
    )]
    Outdated(AgentName),
    /// The project cannot be handed to the agent as it is.
    #[error(transparent)]
    Project(#[from] ProjectError),
    /// Dot's own image was never built.
    #[error("the image of the agents is not built yet: `dot-agents build`")]
    NotBuilt,
    /// The agent took longer than its description lets it.
    #[error("the agent did not answer within {} minutes", .0.as_secs() / 60)]
    TooLong(Duration),
    /// The call was stopped.
    #[error("the call was stopped")]
    Stopped,
    /// The call was to end, and neither it nor its container could be stopped.
    #[error("the call could not be ended: its agent may still be at work")]
    StillRunning(#[source] EngineError),
    /// The agent says it failed.
    #[error("the agent failed: {0}")]
    Failed(String),
}

#[derive(Debug, PartialEq, Eq)]
enum State {
    Absent,
    Present {
        running: bool,
        fingerprint: String,
        id: String,
    },
}

impl Fleet {
    /// Creates the fleet `engine` runs, its containers run as the user. Nothing is started.
    #[must_use]
    pub fn new(engine: Engine) -> Self {
        Self {
            engine,
            owner: Owner {
                user: rustix::process::getuid().as_raw(),
                group: rustix::process::getgid().as_raw(),
            },
        }
    }

    /// Has the agent live: creates its container for `project` when there is none, replaces it
    /// when it sleeps and was created from another description of the agent or before what the
    /// project protects changed, starts it when it sleeps, and returns its name. It sleeps again
    /// a minute after the last call made in it.
    ///
    /// # Errors
    ///
    /// Returns an error if the engine refuses, if the image is missing, if the project cannot be
    /// handed to the agent as it is, or if the container still runs and was created otherwise.
    pub fn start(
        &self,
        (name, spec): (&AgentName, &AgentSpec),
        project: &Project,
        cancellation: &Cancellation,
    ) -> Result<String, CallError> {
        let container = arguments::container_name(name, project);
        let protected = match spec.workspace {
            Access::Write => project.protected()?,
            Access::None | Access::Read => Vec::new(),
        };
        let site = Site {
            project,
            protected: &protected,
            kind: self.engine.kind(),
            owner: self.owner,
        };
        let expected = arguments::fingerprint_of((name, spec), &site);
        match self.made(&container, (name, spec), (&site, &expected), cancellation)? {
            State::Present { fingerprint, .. } if fingerprint != expected => {
                Err(CallError::Outdated(name.clone()))
            }
            State::Present { running: true, .. } => Ok(container),
            State::Present { running: false, .. } | State::Absent => {
                self.engine
                    .ask(["start", &container], QUICK, cancellation)?;
                Ok(container)
            }
        }
    }

    /// Calls the agent: has it live, hands it the prompt, and waits for its answer. A call whose
    /// container went to sleep as it began, before the agent said anything, is made once more.
    ///
    /// # Errors
    ///
    /// Returns an error if the agent cannot live, fails, takes longer than its description lets
    /// it, or if `cancellation` is raised: what the call started in the container is then ended.
    pub fn call(
        &self,
        agent: (&AgentName, &AgentSpec),
        project: &Project,
        call: &Call<'_>,
        cancellation: &Cancellation,
        on_event: &mut dyn FnMut(CallEvent),
    ) -> Result<Answer, CallError> {
        let spec = agent.1;
        let container = self.start(agent, project, cancellation)?;
        let unanswered = match call::run(
            &self.engine,
            &container,
            (spec, project),
            call,
            cancellation,
            on_event,
        ) {
            Ok(answer) => return Ok(answer),
            Err(unanswered) => unanswered,
        };
        let still_running = matches!(
            self.state(&container, cancellation),
            Ok(State::Present { running: true, .. }) | Err(_)
        );
        if !unanswered.may_be_made_again() || still_running {
            return Err(unanswered.error);
        }
        let container = self.start(agent, project, cancellation)?;
        call::run(
            &self.engine,
            &container,
            (spec, project),
            call,
            cancellation,
            on_event,
        )
        .map_err(|unanswered| unanswered.error)
    }

    /// Puts the agent to sleep: its container stops, and keeps what it holds.
    ///
    /// # Errors
    ///
    /// Returns an error if the engine refuses, or the agent has no container for `project`.
    pub fn stop(
        &self,
        name: &AgentName,
        project: &Project,
        cancellation: &Cancellation,
    ) -> Result<(), EngineError> {
        let container = arguments::container_name(name, project);
        self.engine
            .ask(["stop", &container], STOP, cancellation)
            .map(drop)
    }

    /// Removes the container of an agent that sleeps. Its home (its sign-in, its conversations)
    /// is kept for the next one.
    ///
    /// # Errors
    ///
    /// Returns an error if the engine refuses, as it does for a container that runs.
    pub fn remove(
        &self,
        name: &AgentName,
        project: &Project,
        cancellation: &Cancellation,
    ) -> Result<(), EngineError> {
        let container = arguments::container_name(name, project);
        self.engine
            .ask(["rm", &container], STOP, cancellation)
            .map(drop)
    }

    /// Signs the agent in to Claude, in the user's terminal; its home keeps the sign-in.
    ///
    /// # Errors
    ///
    /// Returns an error if the agent cannot live, or if the sign-in does not complete.
    pub fn sign_in(
        &self,
        agent: (&AgentName, &AgentSpec),
        project: &Project,
        cancellation: &Cancellation,
    ) -> Result<(), CallError> {
        let container = self.start(agent, project, cancellation)?;
        let mut command = std::process::Command::new(self.engine.program());
        command
            .args(arguments::sign_in(&container))
            .stdin(Stdio::inherit());
        let mut child = self.engine.spawn(&mut command)?;
        let status = child.wait().map_err(EngineError::Lost)?;
        if status.success() {
            return Ok(());
        }
        Err(CallError::Failed(status.to_string()))
    }

    /// The containers of the fleet, for every project.
    ///
    /// # Errors
    ///
    /// Returns an error if the engine does not answer.
    pub fn list(&self, cancellation: &Cancellation) -> Result<Vec<Listed>, EngineError> {
        let filter = format!("label={AGENT_LABEL}");
        let format = format!(
            "{{{{.Names}}}}\t{{{{.State}}}}\t{{{{.Label \"{AGENT_LABEL}\"}}}}\t{{{{.Label \"{FOLDER_LABEL}\"}}}}"
        );
        let arguments = ["ps", "--all", "--filter", &filter, "--format", &format];
        let printed = self.engine.ask(arguments, QUICK, cancellation)?;
        Ok(printed.lines().filter_map(listed).collect())
    }

    fn state(&self, container: &str, cancellation: &Cancellation) -> Result<State, EngineError> {
        let format = format!(
            "{{{{.State.Status}}}}\t{{{{index .Config.Labels \"{FINGERPRINT_LABEL}\"}}}}\t{{{{.Id}}}}"
        );
        let arguments = [
            "inspect",
            "--type",
            "container",
            "--format",
            &format,
            container,
        ];
        match self.engine.ask(arguments, QUICK, cancellation) {
            Ok(printed) => {
                let mut fields = printed.trim().splitn(3, FIELD);
                let mut field = || fields.next().unwrap_or_default().to_owned();
                Ok(State::Present {
                    running: field() == RUNNING,
                    fingerprint: field(),
                    id: field(),
                })
            }
            Err(EngineError::Refused(why)) if tells_of_absence(&why) => Ok(State::Absent),
            Err(error) => Err(error),
        }
    }

    /// The state of `container` once it is made as `site` wants it, with the fingerprint
    /// `expected`, when it can: created when missing, removed then created again when it sleeps
    /// and was made otherwise.
    fn made(
        &self,
        container: &str,
        (name, spec): (&AgentName, &AgentSpec),
        (site, expected): (&Site<'_>, &str),
        cancellation: &Cancellation,
    ) -> Result<State, CallError> {
        let mut state = self.state(container, cancellation)?;
        if let Some(outdated) = outdated_and_asleep(&state, expected) {
            if let Err(error) = self.engine.ask(["rm", outdated], STOP, cancellation) {
                tracing::warn!(%error, "a container made otherwise could not be removed");
            }
            state = self.state(container, cancellation)?;
        }
        if state == State::Absent {
            self.need_image(spec, cancellation)?;
            let create = arguments::create(container, (name, spec), site);
            let created = self.engine.ask(create, CREATE, cancellation);
            state = self.state(container, cancellation)?;
            if state == State::Absent {
                created?;
            }
        }
        Ok(state)
    }

    fn need_image(&self, spec: &AgentSpec, cancellation: &Cancellation) -> Result<(), CallError> {
        if !spec.uses_the_default_image() {
            return Ok(());
        }
        let arguments = ["image", "inspect", "--format", "{{.Id}}", &spec.image];
        match self.engine.ask(arguments, QUICK, cancellation) {
            Ok(_) => Ok(()),
            Err(EngineError::Refused(why)) if tells_of_absence(&why) => Err(CallError::NotBuilt),
            Err(error) => Err(error.into()),
        }
    }
}

/// The identifier of the container when it sleeps and was made otherwise: removing it by its
/// identifier never removes the one another call may have made meanwhile under the same name.
fn outdated_and_asleep<'a>(state: &'a State, expected: &str) -> Option<&'a str> {
    match state {
        State::Present {
            running: false,
            fingerprint,
            id,
        } if fingerprint != expected => Some(id),
        State::Present { .. } | State::Absent => None,
    }
}

fn tells_of_absence(why: &str) -> bool {
    let why = why.to_ascii_lowercase();
    ABSENT.iter().any(|absent| why.contains(absent))
}

fn listed(line: &str) -> Option<Listed> {
    let mut fields = line.splitn(4, FIELD).map(str::to_owned);
    Some(Listed {
        container: fields.next()?,
        state: fields.next()?,
        agent: fields.next()?,
        folder: fields.next()?,
    })
}

#[cfg(test)]
#[path = "../../../../tests/dot-container/fleet/mod.rs"]
pub(crate) mod tests;
