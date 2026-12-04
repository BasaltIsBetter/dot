use std::io::{self, Write};
use std::path::Path;
use std::process::ChildStdin;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use dot_api::{Cancellation, Prompt, ReplyError, ReplyEvent, Summaries};

use crate::claude_code::error::{ClaudeCodeError, failed};
use crate::claude_code::launch::{Running, command, hand_over, servers};
use crate::claude_code::listen::{Early, Incoming, QUEUED, read_lines};
use crate::claude_code::listing::{self, Inbox, Opening};
use crate::claude_code::output::{Compaction, Line, parse};
use crate::claude_code::prompt_id::PromptId;
use crate::claude_code::{ClaudeCodeChat, EXIT_GRACE};
use crate::pricing;

const SUMMARIZE: &str = "/compact";
const NOTHING_TYPED: &str = "";

struct Settling<'a, 'r> {
    stdin: &'a mut Option<ChildStdin>,
    early: Early<'r>,
}

impl ClaudeCodeChat {
    pub(super) fn summary_window(&self) -> Option<u64> {
        if self.summaries() == Summaries::LeftToClaude {
            return None;
        }
        let price = pricing::price_of(self.model.id);
        self.ledger.window(&price, self.model.context_window)
    }

    pub(super) fn announce_summary(&mut self, on_event: &mut dyn FnMut(ReplyEvent)) {
        if let Some(Compaction { before, after }) = self.unannounced.take() {
            on_event(ReplyEvent::Compacted { before, after });
        }
    }

    pub(crate) fn settle(&mut self, project: Option<&Path>, cancellation: &Cancellation) {
        let price = pricing::price_of(self.model.id);
        if self.summaries() == Summaries::LeftToClaude || !self.ledger.summary_is_due(&price) {
            return;
        }
        if let Err(error) = self.summarize(project, cancellation) {
            tracing::warn!(
                failure = error.failure().text().id(),
                "the conversation was not summarized between two prompts: the next reply has it done"
            );
        }
    }

    fn summarize(
        &mut self,
        project: Option<&Path>,
        cancellation: &Cancellation,
    ) -> Result<(), ReplyError> {
        let program = self
            .program
            .as_deref()
            .ok_or_else(|| failed(ClaudeCodeError::Missing))?;
        let folder = self.folder(project)?;
        let folder = folder.as_path();
        let sources = self.trust.decided_sources(folder);
        let handed = self.handed(folder, sources);
        let servers = servers(self.agents_of(project, NOTHING_TYPED), false);
        let told = (handed.as_ref(), servers.as_deref());
        let options = self.options(told, sources, None, None);
        let launch = command(program, folder, self.model.id, self.effort, options);
        let (running, pipes) = Running::start(launch, cancellation).map_err(failed)?;

        let mut stdin = pipes.stdin;
        let (sender, receiver) = mpsc::sync_channel(QUEUED);
        match pipes.stdout {
            Some(stdout) => drop(thread::spawn(move || read_lines(stdout, &sender))),
            None => drop(sender.send(Incoming::Ended(Ok(())))),
        }
        let kept = self.hide_listings(&mut stdin, &receiver);
        let asked = Prompt {
            text: SUMMARIZE.to_owned(),
            images: Vec::new(),
        };
        let prompt_id = PromptId::fresh();
        let handed = hand_over(stdin.as_mut(), &asked, &prompt_id);
        let summarized = heard_a_summary(kept, &receiver, &prompt_id);
        drop(stdin);
        running.finish(EXIT_GRACE).map_err(failed)?;
        handed.map_err(failed)?;

        if let Some(compaction) = summarized.map_err(failed)? {
            self.ledger.summarized();
            self.in_context.clear();
            self.unannounced = Some(compaction);
        }
        Ok(())
    }

    fn hide_listings(
        &mut self,
        stdin: &mut Option<ChildStdin>,
        incoming: &Receiver<Incoming>,
    ) -> Vec<Incoming> {
        let containers = self.agents.as_ref();
        let describes = |name: &str| containers.is_some_and(|server| server.describes(name));
        let opening = Opening {
            listings: self.listings,
            named: &mut self.named,
            describes: &describes,
        };
        let mut settling = Settling {
            stdin,
            early: Early::new(incoming),
        };
        listing::open(opening, NOTHING_TYPED, &mut settling);
        settling.early.kept
    }
}

impl Inbox for Settling<'_, '_> {
    fn send(&mut self, line: &[u8]) -> io::Result<()> {
        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))?;
        stdin.write_all(line)?;
        stdin.flush()
    }

    fn next_line(&mut self) -> Option<Vec<u8>> {
        self.early.next_line()
    }

    fn aside(&mut self, _before_the_summary: Vec<u8>) {}
}

fn heard_a_summary(
    kept: Vec<Incoming>,
    incoming: &Receiver<Incoming>,
    asked: &PromptId,
) -> io::Result<Option<Compaction>> {
    let mut summarized = None;
    for arrived in kept.into_iter().chain(incoming.iter()) {
        let line = match arrived {
            Incoming::Line(line) => line,
            Incoming::Piece { .. } => continue,
            Incoming::Ended(ended) => {
                ended?;
                break;
            }
        };
        match parse(&line) {
            Ok(Line::System {
                compaction: Some(compaction),
                ..
            }) => summarized = Some(compaction),
            Ok(Line::Result(outcome)) if !outcome.ends_another_turn(asked) => break,
            Ok(_) | Err(_) => {}
        }
    }
    Ok(summarized)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/summary/mod.rs"]
mod tests;
