mod budget;

use std::io::{self, BufReader};
use std::process::{ChildStdout, ExitStatus};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use dot_api::Toolbox;
use dot_process::{LiveOutputs, LivePiece, read_line};

use self::budget::Budget;
pub(crate) use self::budget::Kept;
use crate::claude_code::EXIT_GRACE;
use crate::claude_code::launch::{CANCEL_GRACE, Running};
use crate::claude_code::listen::{Heard, LONGEST_LINE, Listener};

pub(crate) const QUEUED: usize = 64;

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
    ) -> (io::Result<Heard<'h>>, io::Result<ExitStatus>) {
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

            let heard = self.listen(&receiver);
            drop(self.stdin.take());
            let grace = if cancellation.is_cancelled() {
                CANCEL_GRACE
            } else {
                EXIT_GRACE
            };
            let status = running.finish(grace);
            drop(ending);
            (heard, status)
        })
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
