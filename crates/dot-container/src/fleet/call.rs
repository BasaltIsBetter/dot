use std::hash::BuildHasher;
use std::io::{BufReader, Read};
use std::process::{Child, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

use dot_api::Cancellation;
use dot_process::{Waited, read_line};

use crate::engine::run::{heard, listen, refusal};
use crate::engine::{Engine, EngineError, hand_over};
use crate::fleet::CallError;
use crate::fleet::answer::{Answer, CallEvent, Reader};
use crate::fleet::arguments::{self, Ending};
use crate::fleet::project::Project;
use crate::spec::AgentSpec;

const LONGEST_LINE: usize = 4 * 1_024 * 1_024;
const QUEUED: usize = 64;
const LOOK: Duration = Duration::from_millis(50);
const END_IN_TIME: Duration = Duration::from_secs(10);
const STOP_IN_TIME: Duration = Duration::from_secs(30);
const SECONDS_IN_A_MINUTE: u64 = 60;

/// What an agent is called for.
#[derive(Clone, Copy, Debug)]
pub struct Call<'a> {
    /// What it is asked.
    pub prompt: &'a str,
    /// Whether it goes on with its last conversation in this project, or starts a new one.
    pub goes_on: bool,
}

/// Why a call gave no answer.
pub(crate) struct Unanswered {
    pub(crate) error: CallError,
    /// The agent printed nothing at all.
    pub(crate) silent: bool,
}

enum Followed {
    ToTheEnd,
    UntilTooLate,
    UntilStopped,
}

impl Unanswered {
    /// Whether the call may be made once more: the agent failed, or could not be reached, before
    /// it printed anything.
    pub(crate) const fn may_be_made_again(&self) -> bool {
        self.silent && matches!(self.error, CallError::Failed(_) | CallError::Engine(_))
    }
}

pub(crate) fn run(
    engine: &Engine,
    container: &str,
    (spec, project): (&AgentSpec, &Project),
    call: &Call<'_>,
    cancellation: &Cancellation,
    on_event: &mut dyn FnMut(CallEvent),
) -> Result<Answer, Unanswered> {
    let mark = mark();
    let mut child =
        hand_over_the_call(engine, (container, &mark), (spec, project), call).map_err(|error| {
            Unanswered {
                error: error.into(),
                silent: true,
            }
        })?;
    let mut reader = Reader::of(spec.command.is_empty());
    let mut said_anything = false;
    let ended = follow_the_call(
        engine,
        (container, &mark),
        &mut child,
        (spec, cancellation),
        &mut |line| {
            said_anything = true;
            reader.hear(&line, on_event);
        },
    );
    let unanswered = |error| Unanswered {
        error,
        silent: !said_anything,
    };
    let (status, errors) = ended.map_err(unanswered)?;
    match reader.answer() {
        Some(Err(said)) => Err(unanswered(CallError::Failed(said))),
        Some(Ok(answer)) if status.success() => Ok(answer),
        Some(Ok(_)) | None => Err(unanswered(CallError::Failed(refusal(&errors, "", status)))),
    }
}

fn hand_over_the_call(
    engine: &Engine,
    (container, mark): (&str, &str),
    (spec, project): (&AgentSpec, &Project),
    call: &Call<'_>,
) -> Result<Child, EngineError> {
    let mut command = engine.command(arguments::call(
        container,
        spec,
        project,
        (mark, call.goes_on),
    ));
    command.stdin(Stdio::piped());
    for variable in &spec.env {
        if let Some(value) = std::env::var_os(variable) {
            command.env(variable, value);
        }
    }
    let mut child = engine.spawn(&mut command)?;
    if let Some(to) = child.stdin.take() {
        hand_over(call.prompt.to_owned(), to);
    }
    Ok(child)
}

/// Follows what the agent prints until the call ends, then ends what it left running: its
/// status and what it said of its errors.
fn follow_the_call(
    engine: &Engine,
    (container, mark): (&str, &str),
    child: &mut Child,
    (spec, cancellation): (&AgentSpec, &Cancellation),
    on_line: &mut dyn FnMut(Vec<u8>),
) -> Result<(ExitStatus, String), CallError> {
    let errors = child.stderr.take().map(listen);
    let lines = child.stdout.take().map(lines);
    let limit = time_limit(spec);
    let deadline = Instant::now() + limit;
    let followed = follow(lines.as_ref(), deadline, cancellation, on_line);
    drop(lines);
    let ending = match followed {
        Followed::ToTheEnd => {
            dot_process::wait(child, Some(deadline), cancellation).map_err(EngineError::Lost)?
        }
        Followed::UntilTooLate => Waited::TimedOut,
        Followed::UntilStopped => Waited::Cancelled,
    };
    let status = match ending {
        Waited::Exited(status) => status,
        unfinished => {
            end(engine, container, mark, child)?;
            return Err(match unfinished {
                Waited::Cancelled => CallError::Stopped,
                _ => CallError::TooLong(limit),
            });
        }
    };
    end_what_it_left(engine, container, mark);
    Ok((status, heard(errors)?))
}

/// How long one call may take, as the agent's description says.
fn time_limit(spec: &AgentSpec) -> Duration {
    Duration::from_secs(u64::from(spec.minutes) * SECONDS_IN_A_MINUTE)
}

fn follow(
    lines: Option<&Receiver<Vec<u8>>>,
    deadline: Instant,
    cancellation: &Cancellation,
    on_line: &mut dyn FnMut(Vec<u8>),
) -> Followed {
    let Some(lines) = lines else {
        return Followed::ToTheEnd;
    };
    loop {
        if cancellation.is_cancelled() {
            return Followed::UntilStopped;
        }
        if Instant::now() >= deadline {
            return Followed::UntilTooLate;
        }
        match lines.recv_timeout(LOOK) {
            Ok(line) => on_line(line),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Followed::ToTheEnd,
        }
    }
}

/// Ends what the call started inside the container first: ending the engine's client alone
/// leaves it running there. When it cannot be ended alone, or its own first process cannot be
/// found any more, the whole container stops.
fn end(engine: &Engine, container: &str, mark: &str, child: &mut Child) -> Result<(), CallError> {
    let on = Cancellation::new();
    let ended = engine
        .ask(
            arguments::end_call(container, mark, Ending::Abandoned),
            END_IN_TIME,
            &on,
        )
        .or_else(|error| {
            tracing::warn!(%error, "a call cannot be ended alone: its container stops");
            engine.ask(arguments::stop(container), STOP_IN_TIME, &on)
        });
    let stopped = dot_process::stop(child).map_err(EngineError::Lost);
    ended.map_err(CallError::StillRunning)?;
    Ok(stopped?)
}

/// Ends what a call that came to its end left running in the background, as soon as it ends.
/// What cannot be ended so, the container ends once it sleeps.
fn end_what_it_left(engine: &Engine, container: &str, mark: &str) {
    let on = Cancellation::new();
    let script = arguments::end_call(container, mark, Ending::Finished);
    if let Err(error) = engine.ask(script, END_IN_TIME, &on) {
        tracing::warn!(%error, "what a call left running is ended once its container sleeps");
    }
}

fn lines(from: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (to, lines) = sync_channel(QUEUED);
    thread::spawn(move || pass_on(from, &to));
    lines
}

fn pass_on(from: impl Read, to: &SyncSender<Vec<u8>>) {
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    while let Ok(Some(_)) = read_line(&mut from, &mut line, LONGEST_LINE) {
        if to.send(std::mem::take(&mut line)).is_err() {
            return;
        }
    }
}

fn mark() -> String {
    let random = std::hash::RandomState::new();
    let first = random.hash_one(std::process::id());
    let second = random.hash_one(first);
    format!("{first:016x}{second:016x}")
}

#[cfg(test)]
#[path = "../../../../tests/dot-container/fleet/call.rs"]
mod tests;
