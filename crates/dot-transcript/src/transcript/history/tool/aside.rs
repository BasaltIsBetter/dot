use std::time::Instant;

use crate::transcript::entry::Entry;
use crate::transcript::history::Transcript;
use crate::transcript::tool::Aside;

impl Transcript {
    pub(super) fn sum_up(&mut self, position: usize, aside: Aside<'_>, now: Instant) {
        let width = self.width;
        let Some(sum) = self.command_sum_beside(position) else {
            let position = self.below_what_followed(position, now);
            let extended = self
                .entries
                .get_mut(position)
                .is_some_and(|entry| entry.sum_up(aside, now, width));
            if extended {
                self.recount_from(position);
                self.advance_ghost(now);
            }
            return;
        };
        self.settled = self.settled.min(sum);
        let Some(entry) = self.entries.get_mut(sum) else {
            return;
        };
        let rows = entry.row_count();
        if !entry.replace_aside(aside, now, width) {
            return;
        }
        if entry.row_count() != rows {
            self.recount_from(sum);
        }
        self.advance_ghost(now);
    }

    fn command_sum_beside(&self, position: usize) -> Option<usize> {
        if !self.entries.get(position)?.runs_a_command() {
            return None;
        }
        [self.visible_before(position), self.visible_after(position)]
            .into_iter()
            .flatten()
            .find(|&beside| {
                self.is_in_reply(beside)
                    && self
                        .entries
                        .get(beside)
                        .is_some_and(Entry::sums_up_a_command)
            })
    }

    fn below_what_followed(&mut self, position: usize, now: Instant) -> usize {
        if self.visible_after(position).is_none() {
            return position;
        }
        let Some(mark) = self
            .entries
            .get(position)
            .and_then(|entry| entry.mark.as_deref())
        else {
            return position;
        };
        let mut moved = Entry::tool(mark.tool.clone(), mark.started);
        moved.end(now);
        self.push(moved, now);
        self.entries.len() - 1
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-transcript/transcript/history/tool/aside.rs"]
mod tests;
