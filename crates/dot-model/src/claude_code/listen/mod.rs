mod agents;
mod answer;
mod channel;
mod heard;
mod live;

use std::io;
use std::process::ChildStdin;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Instant;

use dot_api::{ReplyEvent, Toolbox};

use crate::claude_code::control::ControlRequest;
use crate::claude_code::launch::SessionId;
use crate::claude_code::loading::InContext;
use crate::claude_code::output::{Compaction, Line, parse};
use crate::claude_code::prompt_id::PromptId;
use crate::context::{Ledger, Request};
use crate::messages::Hands;
use crate::stream::Event;

use self::agents::{Agents, end_tools};
use self::answer::answer;
pub(crate) use self::channel::{Asking, Early, Incoming, Kept, Listened, QUEUED, read_lines};
pub(crate) use self::heard::Heard;
use self::live::{LiveCommands, SHOW_EVERY};

pub(crate) use self::live::live_outputs;

pub(crate) const LONGEST_LINE: usize = 16 * 1_024 * 1_024;
const NO_LONGER_ANSWERED: &str = "Claude Code no longer reads what Dot answers";

pub(crate) struct Listener<'l, 'h, T> {
    pub(crate) session: &'l mut Option<SessionId>,
    pub(crate) ledger: &'l mut Ledger,
    pub(crate) in_context: &'l mut InContext,
    pub(crate) stdin: &'l mut Option<ChildStdin>,
    pub(crate) hands: &'h Hands<'h, T>,
    pub(crate) on_event: &'l mut dyn FnMut(ReplyEvent),
}

impl<'h, T: Toolbox> Listener<'_, 'h, T> {
    pub(crate) fn listen_after(
        &mut self,
        kept: Vec<Incoming>,
        incoming: &Receiver<Incoming>,
        asked: &PromptId,
    ) -> io::Result<Heard<'h>> {
        let folder = self.hands.toolbox.folder();
        let mut heard = Heard::nothing(folder);
        let mut refused = Vec::new();
        let mut agents = Agents::default();
        let mut commands = LiveCommands::new(self.hands.compactor);
        let starts_a_conversation = self.session.is_none();
        let mut answered = false;
        let mut loaded_here = Vec::new();
        let mut kept = kept.into_iter();

        loop {
            let now = Instant::now();
            for event in commands.due(now) {
                (self.on_event)(event);
            }
            if !heard.turn.is_writing() {
                agents.hand_over_held(&mut *self.on_event);
            }
            if !agents.waiting.keeps_listening(now) {
                break;
            }
            let arrived = match kept
                .next()
                .map_or_else(|| incoming.recv_timeout(SHOW_EVERY), Ok)
            {
                Ok(arrived) => arrived,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            let line = match arrived {
                Incoming::Line(line) => line,
                Incoming::Piece {
                    connection,
                    command,
                    bytes,
                } => {
                    let now = Instant::now();
                    let named = command.as_deref();
                    if let Some(event) = commands.heard(connection, named, &bytes, now) {
                        (self.on_event)(event);
                    }
                    continue;
                }
                Incoming::Ended(ended) => {
                    ended?;
                    break;
                }
            };
            let on_event = &mut *self.on_event;
            let mut emit = |event: ReplyEvent| {
                commands.notice(&event);
                on_event(event);
            };
            let parsed = parse(&line);
            heard.understood_a_line |= parsed.is_ok();
            match parsed {
                Ok(Line::System {
                    session_id,
                    compaction,
                }) => {
                    let kept = (&mut *self.session, &mut *self.ledger, &mut *self.in_context);
                    let heard = (session_id.as_deref(), compaction, &loaded_here[..]);
                    if let Some(summary) = keep_what_was_heard(kept, heard) {
                        emit(summary);
                    }
                }
                Ok(Line::Requesting) => agents.waiting.requested(),
                Ok(Line::Stream(event)) => {
                    let opens_a_request = matches!(event, Event::MessageStart { .. });
                    heard.turn.apply(event, &mut emit);
                    if opens_a_request {
                        self.count_request(&mut heard, starts_a_conversation);
                    }
                }
                Ok(Line::RateLimits(limits)) => heard.limits = limits,
                Ok(Line::ToolResults {
                    agent: of_agent,
                    results,
                }) => {
                    let by = of_agent.as_deref();
                    self.in_context.hear(by, &results, &mut loaded_here);
                    let ended = (of_agent, refused.as_slice(), folder);
                    end_tools(results, ended, &mut agents, Instant::now(), &mut emit);
                }
                Ok(Line::Agent(line)) => agents.hear(line, folder, Instant::now(), &mut emit),
                Ok(Line::Control(request)) => self.answer(&request, &mut refused)?,
                Ok(Line::Result(outcome)) if !answered && outcome.ends_another_turn(asked) => {}
                Ok(Line::Result(outcome)) => {
                    answered = true;
                    let failed = outcome.failure().is_some();
                    heard.outcome = Some(outcome);
                    if failed {
                        break;
                    }
                    agents.waiting.idle(Instant::now());
                }
                Ok(Line::Other) | Err(_) => {}
            }
        }
        agents.hand_over_held(&mut *self.on_event);
        Ok(heard)
    }

    fn count_request(&mut self, heard: &mut Heard<'_>, starts_a_conversation: bool) {
        let usage = heard.turn.usage();
        self.ledger.request(Request {
            read: usage.prompt_tokens(),
            written: usage.cache_written(),
            written_for_an_hour: usage.cache_written_for_an_hour(),
        });
        if starts_a_conversation && heard.base_tokens.is_none() {
            heard.base_tokens = read_tokens(usage.prompt_tokens());
        }
    }

    fn answer(&mut self, request: &ControlRequest, refused: &mut Vec<String>) -> io::Result<()> {
        let hands = self.hands;
        let Some(stdin) = self.stdin.as_mut() else {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                NO_LONGER_ANSWERED,
            ));
        };
        let answered = answer(hands, request, (refused, &mut *self.on_event), stdin);
        if answered.is_err() {
            *self.stdin = None;
        }
        answered
    }
}

fn keep_what_was_heard(
    (session, ledger, in_context): (&mut Option<SessionId>, &mut Ledger, &mut InContext),
    (session_id, compaction, loaded_here): (Option<&str>, Option<Compaction>, &[String]),
) -> Option<ReplyEvent> {
    if let Some(id) = session_id.and_then(SessionId::parse) {
        *session = Some(id);
    }
    let Compaction { before, after } = compaction?;
    ledger.summarized();
    in_context.summarized(loaded_here);
    Some(ReplyEvent::Compacted { before, after })
}

fn read_tokens(tokens: u64) -> Option<u64> {
    (tokens > 0).then_some(tokens)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/listen/mod.rs"]
pub(crate) mod tests;
