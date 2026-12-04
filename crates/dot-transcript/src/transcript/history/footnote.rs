use std::ops::Range;
use std::time::Instant;

use crate::reading::rows;
use crate::transcript::entry::{Entry, Kind};
use crate::transcript::history::{Insertion, Transcript};

impl Transcript {
    /// Notes the `answers` the user gave to Claude's questions under the last prompt, as a
    /// footnote: each answer is its label, shown as given, separator included, then the answer.
    /// Answers given later in the same exchange join the same footnote. Returns `false`, and
    /// notes nothing, without any prompt or without answers.
    pub fn footnote(&mut self, answers: &[(&str, &str)], now: Instant) -> bool {
        let Some(prompt) = self.last_prompt else {
            return false;
        };
        if answers.is_empty() {
            return false;
        }
        let position = (prompt + 1..self.entries.len())
            .find(|&position| self.entries[position].kind != Kind::Attachment)
            .unwrap_or(self.entries.len());
        let joins = self
            .entries
            .get(position)
            .is_some_and(|entry| entry.kind == Kind::Footnote);
        let before = self.total();
        let moved_from = if joins {
            self.ends[position]
        } else {
            self.start_of(position)
        };
        if !joins {
            self.entries.insert(position, Entry::footnote(self.width));
            self.shift_from(position);
        }
        self.entries[position].add_answers(answers, now, self.width);
        self.recount_from(position);
        self.insertions.push(Insertion {
            at: rows(moved_from),
            rows: rows(self.total().saturating_sub(before)),
        });
        self.last_arrival = Some(now);
        true
    }

    pub(crate) fn footnoted(&self, prompt: usize) -> Option<Instant> {
        let entry = self.entries[prompt + 1..]
            .iter()
            .find(|entry| entry.kind != Kind::Attachment)?;
        entry.footnote_answers()?.last_at()
    }

    fn shift_from(&mut self, position: usize) {
        let shift = |at: &mut usize| {
            if *at >= position {
                *at += 1;
            }
        };
        self.prompts.iter_mut().for_each(shift);
        self.last_prompt.as_mut().into_iter().for_each(shift);
        for tool in &mut self.running_tools {
            shift(&mut tool.position);
        }
        self.growing.iter_mut().for_each(shift);
        shift(&mut self.reply_start);
        self.settled = self.settled.min(position);
        if let Some(returned) = self.returned.as_mut() {
            returned.question = shifted(&returned.question, position);
        }
        if let Some(ghost) = self.ghost.as_mut() {
            ghost.shift_from(position);
        }
    }
}

pub(crate) fn shifted(range: &Range<usize>, position: usize) -> Range<usize> {
    let shift = |at: usize| if at > position { at + 1 } else { at };
    let start = if range.start >= position {
        range.start + 1
    } else {
        range.start
    };
    start..shift(range.end).max(start)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-transcript/transcript/history/footnote.rs"]
mod tests;
