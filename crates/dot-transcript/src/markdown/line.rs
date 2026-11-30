use crate::code::CodeLanguage;
use crate::markdown::Markdown;
use crate::markdown::block::{Fence, Opening, opening};
use crate::markdown::shown::{HEADING, Look};

const LONGEST_OPENING: usize = 256;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Pending {
    pub(super) kind: Option<Kind>,
    pub(super) raw: String,
    pub(super) before: Option<char>,
    pub(super) from: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Prose(Look),
    Verbatim,
    Code(CodeLanguage),
    Fence(Option<Fence>),
}

impl Pending {
    pub(super) fn at(from: usize) -> Self {
        Self {
            from,
            ..Self::default()
        }
    }
}

impl Markdown {
    pub(super) fn decide_at_once(&mut self, line: &str) {
        let undecided = self.line.kind.is_none() && self.line.raw.is_empty();
        if undecided && opening(line, self.fence.as_ref(), false) == Some(Opening::PLAIN) {
            self.begin(Opening::PLAIN);
        }
    }

    pub(super) fn passes(&self, line: &str) -> Option<Look> {
        if !self.line.raw.is_empty() {
            return None;
        }
        match self.line.kind? {
            Kind::Prose(look) if !line.bytes().any(is_special) => Some(look),
            Kind::Verbatim => Some(Look::default()),
            _ => None,
        }
    }

    pub(super) fn kind(&mut self, complete: bool) -> Option<Kind> {
        if let Some(kind) = self.line.kind {
            return Some(kind);
        }
        let raw = &self.line.raw;
        let opening = opening(raw, self.fence.as_ref(), complete)
            .or_else(|| (raw.len() >= LONGEST_OPENING).then_some(Opening::PLAIN))?;
        Some(self.begin(opening))
    }

    fn begin(&mut self, opening: Opening) -> Kind {
        let kind = match opening {
            Opening::Prose { skip, heading } => {
                self.line.raw.drain(..skip.min(self.line.raw.len()));
                Kind::Prose(if heading { HEADING } else { Look::default() })
            }
            Opening::Table => Kind::Verbatim,
            Opening::Code => Kind::Code(
                self.fence
                    .map_or(CodeLanguage::Plain, |fence| fence.language),
            ),
            Opening::Opens(fence) => Kind::Fence(Some(fence)),
            Opening::Closes => Kind::Fence(None),
        };
        self.line.kind = Some(kind);
        kind
    }
}

const fn is_special(byte: u8) -> bool {
    matches!(byte, b'*' | b'_' | b'~' | b'`' | b'[' | b'\\')
}

#[cfg(test)]
#[path = "../../../../tests/dot-transcript/markdown/line.rs"]
mod tests;
