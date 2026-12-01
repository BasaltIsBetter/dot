use std::path::Path;

use dot_api::{Limits, Reply};

use crate::claude_code::output::Outcome;
use crate::pricing;
use crate::stream::Turn;

pub(crate) struct Heard<'a> {
    pub(crate) turn: Turn<'a>,
    pub(crate) base_tokens: Option<u64>,
    pub(crate) limits: Limits,
    pub(crate) outcome: Option<Outcome>,
    pub(crate) understood_a_line: bool,
}

impl<'a> Heard<'a> {
    pub(crate) fn nothing(folder: Option<&'a Path>) -> Self {
        Self {
            turn: Turn::listening(folder),
            base_tokens: None,
            limits: Limits::default(),
            outcome: None,
            understood_a_line: false,
        }
    }

    pub(crate) fn spent(&self) -> Reply {
        let usage = self.turn.usage();
        let cost = self
            .outcome
            .as_ref()
            .map_or_else(|| pricing::cost(self.turn.model(), usage), Outcome::cost);
        Reply {
            context_tokens: usage.context_tokens(),
            base_tokens: self.base_tokens,
            output_tokens: self.turn.output_tokens(),
            cost,
            limits: self.limits,
        }
    }
}
