use std::time::{Duration, Instant};

use crate::conversation::GOOD;
use crate::sessions::card::{Card, State};
use dot_transcript::Ink;

const JUST_FINISHED: Duration = Duration::from_millis(2_600);
const ASKING: &str = "?";
const WRITING: &str = "●";
const PAUSED: &str = "‖";
const JUST_DONE: &str = "✓";
const UNREAD: &str = "◆";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Standing {
    Here,
    Asking,
    Writing,
    Paused,
    Done,
    Unread,
    Idle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Glyph {
    pub(crate) text: &'static str,
    pub(crate) ink: Ink,
    pub(crate) bold: bool,
    pub(crate) pulses: bool,
}

impl Standing {
    pub(crate) fn of(card: &Card, now: Instant) -> Self {
        match card.state {
            State::Asking(_) => Self::Asking,
            _ if card.here => Self::Here,
            State::Writing => Self::Writing,
            State::Paused => Self::Paused,
            State::Unread(since) if now.saturating_duration_since(since) < JUST_FINISHED => {
                Self::Done
            }
            State::Unread(_) => Self::Unread,
            State::Idle => Self::Idle,
        }
    }

    pub(crate) const fn is_lit(self) -> bool {
        matches!(self, Self::Here | Self::Asking)
    }

    pub(crate) fn glyph(self, card: &Card) -> Option<Glyph> {
        let glyph = |text, ink| Glyph {
            text,
            ink,
            bold: false,
            pulses: false,
        };
        match self {
            Self::Here | Self::Idle => None,
            Self::Asking => Some(Glyph {
                bold: true,
                ..glyph(ASKING, card.colour)
            }),
            Self::Writing => Some(Glyph {
                pulses: true,
                ..glyph(WRITING, card.colour)
            }),
            Self::Paused => Some(glyph(PAUSED, Ink::Secondary)),
            Self::Done if card.states => Some(glyph(JUST_DONE, Ink::Rgb(GOOD))),
            Self::Done => Some(glyph(JUST_DONE, Ink::Full)),
            Self::Unread => Some(glyph(UNREAD, Ink::Full)),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sessions/ribbon/state.rs"]
mod tests;
