use std::io::{self, BufReader};
use std::process::{ChildStdout, ExitStatus};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread;
use std::time::Instant;

use dot_api::{Prompt, Toolbox};
use dot_process::{LiveOutputs, LivePiece, read_line};

use crate::claude_code::EXIT_GRACE;
use crate::claude_code::launch::{CANCEL_GRACE, Running, hand_over};
use crate::claude_code::listen::answer::Opened;
use crate::claude_code::listen::{Heard, LONGEST_LINE, Listener};
use crate::claude_code::listing::{self, Opening, PATIENCE, rewritten};

pub(crate) const QUEUED: usize = 64;

pub(crate) struct Asking<'a> {
    pub(crate) prompt: Prompt,
    pub(crate) typed: usize,
    pub(crate) opening: Opening<'a>,
}

pub(crate) struct Listened<'h> {
    pub(crate) heard: io::Result<Heard<'h>>,
    pub(crate) status: io::Result<ExitStatus>,
    pub(crate) handed: io::Result<()>,
}

pub(crate) struct Early<'r> {
    incoming: &'r Receiver<Incoming>,
    until: Instant,
    pub(crate) kept: Vec<Incoming>,
    ended: bool,
}

#[derive(Debug)]
pub(crate) enum Incoming {
    Line(Vec<u8>),
    Piece {
        connection: u64,
        command: String,
        bytes: Vec<u8>,
    },
    Ended(io::Result<()>),
}

struct Ending<'a> {
    finished: &'a AtomicBool,
    live: Option<&'a LiveOutputs>,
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
            let ending = Ending {
                finished: &finished,
                live,
            };
            let (sender, receiver) = mpsc::sync_channel(QUEUED);
            match stdout {
                Some(stdout) => {
                    let lines = sender.clone();
                    let reader = thread::spawn(move || read_lines(stdout, &lines));
                    drop(reader);
                }
                None => drop(sender.send(Incoming::Ended(Ok(())))),
            }
            if let Some(live) = live {
                let pieces = sender.clone();
                scope.spawn(move || {
                    let forward =
                        move |piece: LivePiece<'_>| drop(pieces.try_send(piece_of(piece)));
                    live.serve(&forward);
                });
            }
            scope.spawn(|| running.end_when_cancelled(cancellation, &finished, CANCEL_GRACE));
            drop(sender);

            let (kept, handed) = self.ask(asking, &receiver);
            let heard = self.listen_after(kept, &receiver);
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
            opening,
        } = asking;
        let mut early = Early::new(incoming);
        let typed_text = prompt.text.get(..typed).unwrap_or_default();
        let mut inbox = Opened {
            listener: self,
            early: &mut early,
        };
        let rewrites = listing::open(opening, typed_text, &mut inbox);
        if !rewrites.is_empty() {
            prompt.text = rewritten(&prompt.text, &rewrites);
        }
        let handed = hand_over(self.stdin.as_mut(), &prompt);
        (early.kept, handed)
    }
}

impl<'r> Early<'r> {
    pub(crate) fn new(incoming: &'r Receiver<Incoming>) -> Self {
        Self {
            incoming,
            until: Instant::now() + PATIENCE,
            kept: Vec::new(),
            ended: false,
        }
    }

    pub(crate) fn next_line(&mut self) -> Option<Vec<u8>> {
        while !self.ended {
            let left = self.until.saturating_duration_since(Instant::now());
            match self.incoming.recv_timeout(left) {
                Ok(Incoming::Line(line)) => return Some(line),
                Ok(other) => {
                    self.ended = matches!(other, Incoming::Ended(_));
                    self.kept.push(other);
                }
                Err(_) => return None,
            }
        }
        None
    }
}

impl Drop for Ending<'_> {
    fn drop(&mut self) {
        self.finished.store(true, Ordering::Release);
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
    let mut reader = BufReader::new(stdout);
    let mut line = Vec::new();
    loop {
        let arrived = match read_line(&mut reader, &mut line, LONGEST_LINE) {
            Ok(Some(dot_process::Line::Cut)) => continue,
            Ok(Some(dot_process::Line::Whole)) => Incoming::Line(std::mem::take(&mut line)),
            Ok(None) => Incoming::Ended(Ok(())),
            Err(error) => Incoming::Ended(Err(error)),
        };
        let last = matches!(arrived, Incoming::Ended(_));
        if into.send(arrived).is_err() || last {
            return;
        }
    }
}

fn piece_of(piece: LivePiece<'_>) -> Incoming {
    Incoming::Piece {
        connection: piece.connection,
        command: piece.command.to_owned(),
        bytes: piece.bytes.to_vec(),
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/listen/channel.rs"]
mod tests;
