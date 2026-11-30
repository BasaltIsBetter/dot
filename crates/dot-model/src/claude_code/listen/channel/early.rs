use std::sync::mpsc::Receiver;
use std::time::Instant;

use crate::claude_code::listen::channel::Incoming;
use crate::claude_code::listing::PATIENCE;

pub(crate) struct Early<'r> {
    incoming: &'r Receiver<Incoming>,
    until: Instant,
    pub(crate) kept: Vec<Incoming>,
    ended: bool,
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
                Ok(Incoming::Line(line)) => return Some(line.into_bytes()),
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

#[cfg(test)]
#[path = "../../../../../../tests/dot-model/claude_code/listen/channel/early.rs"]
mod tests;
