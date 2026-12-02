use std::ops::Range;
use std::time::Instant;

#[derive(Debug)]
pub(super) struct SubjectView {
    rows: Vec<Range<usize>>,
    room: usize,
    first: usize,
    seen_to: usize,
    moved_at: Instant,
}

impl SubjectView {
    pub(super) const fn new(rows: Vec<Range<usize>>, now: Instant) -> Self {
        Self {
            rows,
            room: 0,
            first: 0,
            seen_to: 0,
            moved_at: now,
        }
    }

    pub(super) fn shown(&self) -> &[Range<usize>] {
        self.rows.get(self.shown_range()).unwrap_or_default()
    }

    pub(super) const fn hidden_above(&self) -> usize {
        self.first
    }

    pub(super) fn hidden_below(&self) -> usize {
        self.rows.len().saturating_sub(self.shown_range().end)
    }

    pub(super) fn is_seen_whole(&self) -> bool {
        self.rows.last().is_none_or(|row| self.seen_to >= row.end)
    }

    pub(super) const fn moved_at(&self) -> Instant {
        self.moved_at
    }

    pub(super) fn fit_to(&mut self, room: usize) {
        if self.room == room {
            return;
        }
        self.room = room;
        self.first = self.first.min(self.last_first());
        self.see();
    }

    pub(super) fn rewrap(&mut self, rows: Vec<Range<usize>>) {
        let first_byte = self.rows.get(self.first).map_or(0, |row| row.start);
        self.rows = rows;
        let first = self.rows.partition_point(|row| row.end <= first_byte);
        self.first = first.min(self.last_first());
        self.see();
    }

    pub(super) fn page_down(&mut self, now: Instant) {
        self.move_to(self.first.saturating_add(self.room), now);
    }

    pub(super) fn page_up(&mut self, now: Instant) {
        self.move_to(self.first.saturating_sub(self.room), now);
    }

    fn shown_range(&self) -> Range<usize> {
        let end = self.first.saturating_add(self.room).min(self.rows.len());
        self.first.min(end)..end
    }

    fn last_first(&self) -> usize {
        self.rows.len().saturating_sub(self.room)
    }

    fn move_to(&mut self, first: usize, now: Instant) {
        let first = first.min(self.last_first());
        if first == self.first {
            return;
        }
        self.first = first;
        self.moved_at = now;
        self.see();
    }

    fn see(&mut self) {
        if let Some(row) = self.shown().last() {
            self.seen_to = self.seen_to.max(row.end);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/question/view.rs"]
mod tests;
