mod block;
mod inline;
mod line;
mod shown;
mod style;

use crate::wrap::NEW_LINE;

use self::block::Fence;
use self::inline::decode;
use self::line::{Kind, Pending};
use self::shown::{Looks, code_looks, replace_tail};

pub(crate) use self::shown::{Look, Styled};
pub use self::style::{Face, Style};

const LONGEST_UNSETTLED: usize = 4_096;

/// Markdown read as it streams in: the text it shows, and how that text looks.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Markdown {
    looks: Looks,
    fence: Option<Fence>,
    line: Pending,
}

impl Markdown {
    pub(crate) fn looks(&self) -> &[Styled] {
        self.looks.as_slice()
    }

    pub(crate) const fn unsettled(&self) -> usize {
        self.line.raw.len()
    }

    pub(crate) fn feed(&mut self, piece: &str, text: &mut String) -> Option<usize> {
        let mut changed = None;
        for segment in piece.split_inclusive(NEW_LINE) {
            let (line, ends) = match segment.strip_suffix(NEW_LINE) {
                Some(line) => (line, true),
                None => (segment, false),
            };
            changed = earliest(changed, self.take(line, text));
            if ends {
                changed = earliest(changed, self.end_line(text));
            }
        }
        changed
    }

    pub(crate) fn finish(&mut self, text: &mut String) -> Option<usize> {
        let changed = if self.line.raw.is_empty() {
            None
        } else {
            self.decode(text, true)
        };
        self.line = Pending::at(text.len());
        self.fence = None;
        self.looks.shrink_to_fit();
        changed
    }

    fn take(&mut self, line: &str, text: &mut String) -> Option<usize> {
        if line.is_empty() {
            return None;
        }
        self.decide_at_once(line);
        if let Some(look) = self.passes(line) {
            let start = text.len();
            self.looks.set(start, look);
            text.push_str(line);
            self.settle(line.chars().next_back(), text.len());
            return Some(start);
        }
        let mut changed = None;
        let mut rest = line;
        while !rest.is_empty() {
            let room = LONGEST_UNSETTLED.saturating_sub(self.line.raw.len());
            let cut = match rest.floor_char_boundary(room) {
                0 => rest.chars().next().map_or(rest.len(), char::len_utf8),
                cut => cut,
            };
            let (now, later) = rest.split_at(cut);
            self.line.raw.push_str(now);
            changed = earliest(changed, self.decode(text, false));
            if self.line.raw.len() >= LONGEST_UNSETTLED {
                changed = earliest(changed, self.decode(text, true));
            }
            rest = later;
        }
        changed
    }

    fn end_line(&mut self, text: &mut String) -> Option<usize> {
        let shown_whole = self.line.raw.is_empty() && self.line.kind.is_some();
        let changed = if shown_whole {
            None
        } else {
            self.decode(text, true)
        };
        let line_break = if let Some(Kind::Fence(fence)) = self.line.kind {
            self.fence = fence;
            None
        } else {
            let at = text.len();
            text.push(NEW_LINE);
            Some(at)
        };
        self.line = Pending::at(text.len());
        earliest(changed, line_break)
    }

    fn decode(&mut self, text: &mut String, complete: bool) -> Option<usize> {
        let Some(kind) = self.kind(complete) else {
            return self.show_while_undecided(text);
        };
        let raw = &self.line.raw;
        let (shown, looks, settled) = match kind {
            Kind::Prose(base) => {
                let decoded = decode(raw, self.line.before, !complete, base);
                (decoded.text, decoded.looks, decoded.settled)
            }
            Kind::Verbatim => (raw.clone(), vec![(0, Look::default())], true),
            Kind::Code(language) => (raw.clone(), code_looks(raw, language), complete),
            Kind::Fence(_) => (String::new(), Vec::new(), complete),
        };
        let changed = self.show(text, &shown, &looks);
        if settled {
            let last = self.line.raw.chars().next_back();
            self.line.raw.clear();
            self.settle(last, text.len());
        }
        changed
    }

    fn show(&mut self, text: &mut String, shown: &str, looks: &[(usize, Look)]) -> Option<usize> {
        self.looks.replace_from(self.line.from, looks);
        replace_tail(text, self.line.from, shown)
    }

    fn show_while_undecided(&mut self, text: &mut String) -> Option<usize> {
        let raw = &self.line.raw;
        if raw.bytes().all(|byte| byte == b' ') {
            let blank = raw.clone();
            return self.show(text, &blank, &[(0, Look::default())]);
        }
        self.show(text, "", &[])
    }

    fn settle(&mut self, last: Option<char>, shown_end: usize) {
        self.line.before = last.or(self.line.before);
        self.line.from = shown_end;
    }
}

fn earliest(first: Option<usize>, second: Option<usize>) -> Option<usize> {
    first.into_iter().chain(second).min()
}

#[cfg(test)]
#[path = "../../../../tests/dot-transcript/markdown/mod.rs"]
mod tests;
