use std::mem;

use dot_transcript::rows;

const TABLE_EDGES: [char; 5] = ['|', '│', '┌', '├', '└'];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Heard {
    Words { count: u32, share: f64 },
    ToolStarted { index: usize, agent: bool },
    ToolEnded { failed: bool, progress: f64 },
    Settled,
    Asked,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Place {
    #[default]
    LineStart,
    Gap,
    Word,
    TableRow,
}

#[derive(Debug, Default)]
pub(crate) struct Audible {
    heard: Vec<Heard>,
    column: usize,
    place: Place,
    started: usize,
    ended: usize,
    wrote: bool,
}

impl Audible {
    pub(crate) fn wrote(&mut self, piece: &str, width: usize) {
        let count = piece
            .chars()
            .map(|character| u32::from(self.tick(character)))
            .sum();
        if count == 0 {
            return;
        }
        self.wrote = true;
        let width = width.max(1);
        let share = rows(self.column % width) / rows(width);
        self.heard.push(Heard::Words { count, share });
    }

    pub(crate) fn tool_started(&mut self, agent: bool) {
        self.heard.push(Heard::ToolStarted {
            index: self.started,
            agent,
        });
        self.started += 1;
        self.wrote = true;
    }

    pub(crate) fn tool_ended(&mut self, failed: bool) {
        self.ended += 1;
        let progress = rows(self.ended.min(self.started)) / rows(self.started.max(1));
        self.heard.push(Heard::ToolEnded { failed, progress });
    }

    pub(crate) fn settled(&mut self, well: bool) {
        if well && self.wrote {
            self.heard.push(Heard::Settled);
        }
        *self = Self {
            heard: mem::take(&mut self.heard),
            ..Self::default()
        };
    }

    pub(crate) fn asked(&mut self) {
        self.heard.push(Heard::Asked);
    }

    pub(crate) fn take(&mut self) -> Vec<Heard> {
        mem::take(&mut self.heard)
    }

    pub(crate) fn forget(&mut self) {
        *self = Self::default();
    }

    fn tick(&mut self, character: char) -> bool {
        if character == '\n' {
            self.column = 0;
            self.place = Place::LineStart;
            return false;
        }
        self.column += 1;
        let blank = character.is_whitespace();
        let (place, ticks) = match (self.place, blank) {
            (Place::TableRow, _) => (Place::TableRow, false),
            (Place::LineStart, true) => (Place::LineStart, false),
            (Place::LineStart, false) if TABLE_EDGES.contains(&character) => {
                (Place::TableRow, true)
            }
            (_, true) => (Place::Gap, false),
            (Place::Word, false) => (Place::Word, false),
            (Place::LineStart | Place::Gap, false) => (Place::Word, true),
        };
        self.place = place;
        ticks
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/audible.rs"]
mod tests;
