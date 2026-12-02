mod budget;
mod early;

use std::io::{self, BufReader};
use std::process::{ChildStdout, ExitStatus};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use dot_api::{Prompt, Toolbox};
use dot_process::{LiveOutputs, LivePiece, read_line};

use self::budget::Budget;
pub(crate) use self::budget::Kept;
pub(crate) use self::early::Early;
use crate::claude_code::EXIT_GRACE;
use crate::claude_code::launch::{CANCEL_GRACE, Running, hand_over};
use crate::claude_code::listen::answer::Opened;
use crate::claude_code::listen::{Heard, LONGEST_LINE, Listener};
use crate::claude_code::listing::{self, Opening, rewritten};
use crate::claude_code::loading::{ask_to_load, opens_with_a_command, waiting};
use crate::claude_code::prompt_id::PromptId;

pub(crate) const QUEUED: usize = 64;

pub(crate) struct Asking<'a> {
    pub(crate) prompt: Prompt,
    pub(crate) typed: usize,
    pub(crate) id: &'a PromptId,
    pub(crate) opening: Opening<'a>,
}

pub(crate) struct Listened<'h> {
    pub(crate) heard: io::Result<Heard<'h>>,
    pub(crate) status: io::Result<ExitStatus>,
    pub(crate) handed: io::Result<()>,
}

#[derive(Debug)]
pub(crate) enum Incoming {
    Line(Kept),
    Piece {
        connection: u64,
        command: Option<String>,
        bytes: Kept,
    },
    Ended(io::Result<()>),
}

struct Ending<'a> {
    finished: &'a AtomicBool,
    live: Option<&'a LiveOutputs>,
    budget: &'a Budget,
}

impl<'h, T: Toolbox> Listener<'_, 'h, T> {
    pub(crate) fn listen_to(
        mut self,
        stdout: Option<ChildStdout>,
        live: Option<&LiveOutputs>,
        running: &Running,
        asking: Asking<'_>,
    ) -> Listened<'h> {
        let cancellation = self.hands.cancellation;
        let finished = AtomicBool::new(false);
        thread::scope(|scope| {
            let budget = Arc::new(Budget::default());
            let ending = Ending {
                finished: &finished,
                live,
                budget: &budget,
            };
            let (sender, receiver) = mpsc::sync_channel(QUEUED);
            match stdout {
                Some(stdout) => {
                    let lines = sender.clone();
                    let held = Arc::clone(&budget);
                    let reader =
                        thread::spawn(move || read_lines_within(stdout, &lines, Some(&held)));
                    drop(reader);
                }
                None => drop(sender.send(Incoming::Ended(Ok(())))),
            }
            if let Some(live) = live {
                let pieces = sender.clone();
                let held = Arc::clone(&budget);
                scope.spawn(move || {
                    let named = Mutex::new(Vec::new());
                    let forward = move |piece: LivePiece<'_>| {
                        forward_piece(piece, (&pieces, &held, &named));
                    };
                    live.serve(&forward);
                });
            }
            scope.spawn(|| running.end_when_cancelled(cancellation, &finished, CANCEL_GRACE));
            drop(sender);

            let asked = asking.id;
            let (kept, handed) = self.ask(asking, &receiver);
            let heard = self.listen_after(kept, &receiver, asked);
            drop(self.stdin.take());
            let grace = if cancellation.is_cancelled() {
                CANCEL_GRACE
            } else {
                EXIT_GRACE
            };
            let status = running.finish(grace);
            drop(ending);
            Listened {
                heard,
                status,
                handed,
            }
        })
    }

    fn ask(
        &mut self,
        asking: Asking<'_>,
        incoming: &Receiver<Incoming>,
    ) -> (Vec<Incoming>, io::Result<()>) {
        let Asking {
            mut prompt,
            typed,
            id,
            opening,
        } = asking;
        let Opening {
            listings,
            named,
            describes,
        } = opening;
        let mut early = Early::new(incoming);
        let typed_text = prompt.text.get(..typed).unwrap_or_default();
        let commanded = opens_with_a_command(typed_text);
        let mut inbox = Opened {
            listener: self,
            early: &mut early,
        };
        let reopened = Opening {
            listings,
            named: &mut *named,
            describes,
        };
        let answered = listing::open(reopened, typed_text, &mut inbox);
        if !answered.rewrites.is_empty() {
            prompt.text = rewritten(&prompt.text, &answered.rewrites);
        }
        if !commanded {
            let offered = answered.every_skill.as_ref();
            let waiting = waiting(&named.loaded, self.in_context, offered);
            ask_to_load(&mut prompt.text, &waiting);
        }
        let handed = hand_over(self.stdin.as_mut(), &prompt, id);
        (early.kept, handed)
    }
}

impl Drop for Ending<'_> {
    fn drop(&mut self) {
        self.finished.store(true, Ordering::Release);
        self.budget.close();
        let Some(live) = self.live else {
            return;
        };
        if let Err(error) = live.end_commands(dot_process::GRACE) {
            tracing::warn!(%error, "Dot could not end what Claude's commands left running");
        }
        live.stop();
    }
}

pub(crate) fn read_lines(stdout: impl io::Read, into: &SyncSender<Incoming>) {
    read_lines_within(stdout, into, None);
}

pub(crate) fn read_lines_within(
    stdout: impl io::Read,
    into: &SyncSender<Incoming>,
    budget: Option<&Arc<Budget>>,
) {
    let mut reader = BufReader::new(stdout);
    let mut line = Vec::new();
    loop {
        let arrived = match read_line(&mut reader, &mut line, LONGEST_LINE) {
            Ok(Some(dot_process::Line::Cut)) => continue,
            Ok(Some(dot_process::Line::Whole)) => {
                let held = line.len();
                if budget.is_some_and(|budget| !budget.wait_for(held)) {
                    return;
                }
                let bytes = std::mem::take(&mut line);
                Incoming::Line(match budget {
                    Some(budget) => Kept::within(bytes, budget, held),
                    None => Kept::new(bytes),
                })
            }
            Ok(None) => Incoming::Ended(Ok(())),
            Err(error) => Incoming::Ended(Err(error)),
        };
        let last = matches!(arrived, Incoming::Ended(_));
        if into.send(arrived).is_err() || last {
            return;
        }
    }
}

fn forward_piece(
    piece: LivePiece<'_>,
    (into, budget, named): (&SyncSender<Incoming>, &Arc<Budget>, &Mutex<Vec<u64>>),
) {
    let mut named = named.lock().unwrap_or_else(PoisonError::into_inner);
    let naming = !named.contains(&piece.connection);
    let command = naming.then(|| piece.command.to_owned());
    let size = piece.bytes.len() + command.as_ref().map_or(0, String::len);
    if !piece.bytes.is_empty() && !budget.take(size) {
        return;
    }
    let kept = if piece.bytes.is_empty() {
        Kept::new(Vec::new())
    } else {
        Kept::within(piece.bytes.to_vec(), budget, size)
    };
    let sent = into.try_send(Incoming::Piece {
        connection: piece.connection,
        command,
        bytes: kept,
    });
    if piece.bytes.is_empty() {
        named.retain(|&connection| connection != piece.connection);
    } else if sent.is_ok() && naming {
        named.push(piece.connection);
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-model/claude_code/listen/channel/mod.rs"]
mod tests;
