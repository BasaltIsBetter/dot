use std::ops::Range;
use std::time::Instant;

use crate::line::TextWidth;
use crate::transcript::entry::rows::narrowed;
use crate::transcript::entry::{Entry, Kind};
use crate::wrap::{NEW_LINE, normalized, wrap};

pub(crate) const FOOTNOTE_HANG: usize = 2;
const SPACE: char = ' ';

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Footnote {
    answers: Vec<Answered>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Answered {
    pub(crate) label: Range<usize>,
    pub(crate) at: Instant,
}

impl Footnote {
    pub(crate) fn last_at(&self) -> Option<Instant> {
        self.answers.last().map(|answered| answered.at)
    }

    pub(crate) fn holding(&self, offset: usize) -> Option<&Answered> {
        let following = self
            .answers
            .partition_point(|answered| answered.label.start <= offset);
        self.answers.get(following.checked_sub(1)?)
    }

    pub(crate) fn labels(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        self.answers.iter().map(|answered| answered.label.clone())
    }
}

impl Entry {
    pub(crate) fn footnote(width: TextWidth) -> Self {
        let mut entry = Self::empty(Kind::Footnote, width);
        entry.footnote = Some(Box::new(Footnote {
            answers: Vec::new(),
        }));
        entry
    }

    pub(crate) fn add_answers(&mut self, answers: &[(&str, &str)], now: Instant, width: TextWidth) {
        let Some(footnote) = self.footnote.as_deref_mut() else {
            return;
        };
        for (label, answer) in answers {
            if !self.text.is_empty() {
                self.text.push(NEW_LINE);
            }
            let start = self.text.len();
            push_flat(&mut self.text, label);
            footnote.answers.push(Answered {
                label: start..self.text.len(),
                at: now,
            });
            push_flat(&mut self.text, answer);
        }
        self.rows = narrowed(footnote_rows(&self.text, width), 0);
    }

    pub(crate) fn footnote_answers(&self) -> Option<&Footnote> {
        self.footnote.as_deref()
    }
}

pub(super) fn footnote_rows(text: &str, width: TextWidth) -> Vec<Range<usize>> {
    let room = width.columns().saturating_sub(FOOTNOTE_HANG).max(1);
    let mut rows = Vec::new();
    let mut start = 0;
    for line in text.split(NEW_LINE) {
        rows.extend(
            wrap(line, room)
                .into_iter()
                .map(|row| start + row.start..start + row.end),
        );
        start += line.len() + NEW_LINE.len_utf8();
    }
    rows
}

fn push_flat(text: &mut String, piece: &str) {
    let cleaned = normalized(piece, usize::MAX);
    text.extend(cleaned.chars().map(|character| {
        if character == NEW_LINE {
            SPACE
        } else {
            character
        }
    }));
}

#[cfg(test)]
#[path = "../../../../../tests/dot-transcript/transcript/entry/footnote.rs"]
mod tests;
