const STAR: char = '*';
const UNDERSCORE: char = '_';
pub(super) const TILDE: char = '~';
pub(super) const STRIKE_LENGTH: usize = 2;
pub(super) const STRONG_LENGTH: usize = 2;
pub(super) const RULE_OF_THREE: usize = 3;
const LONGEST_OPTIMISTIC: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stress {
    Emphasis,
    Strong,
    Strike,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Literal,
    Hidden,
    Opens(Stress),
    Closes(Stress),
    Withheld,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Space,
    Punctuation,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Run {
    pub(super) character: char,
    pub(super) length: usize,
    pub(super) can_open: bool,
    pub(super) can_close: bool,
    pub(super) at_end: bool,
    low: usize,
    high: usize,
    pub(super) roles: Vec<Role>,
}

impl Run {
    pub(super) fn new(
        character: char,
        length: usize,
        [before, after]: [Option<char>; 2],
        at_end: bool,
    ) -> Self {
        let [before, after] = [side_of(before), side_of(after)];
        let left = is_left_flanking(before, after);
        let right = is_right_flanking(before, after);
        let (can_open, can_close) = if character == UNDERSCORE {
            (
                left && (!right || before == Side::Punctuation),
                right && (!left || after == Side::Punctuation),
            )
        } else {
            (left, right)
        };
        Self {
            character,
            length,
            can_open,
            can_close,
            at_end,
            low: 0,
            high: length,
            roles: vec![Role::Literal; length],
        }
    }

    pub(super) const fn remaining(&self) -> usize {
        self.high - self.low
    }

    pub(super) fn fits(&self, closer: &Self) -> bool {
        if self.character != closer.character || self.remaining() == 0 {
            return false;
        }
        if self.character == TILDE {
            return self.remaining() == STRIKE_LENGTH && closer.remaining() == STRIKE_LENGTH;
        }
        let either_way = self.can_close || closer.can_open;
        let sum = self.length + closer.length;
        let forbidden = either_way
            && sum.is_multiple_of(RULE_OF_THREE)
            && !self.length.is_multiple_of(RULE_OF_THREE);
        !forbidden
    }

    pub(super) fn open(&mut self, used: usize, stress: Stress) {
        self.high -= used;
        mark(
            &mut self.roles[self.high..self.high + used],
            Role::Opens(stress),
        );
    }

    pub(super) fn close(&mut self, used: usize, stress: Stress) {
        mark(
            &mut self.roles[self.low..self.low + used],
            Role::Closes(stress),
        );
        self.low += used;
    }

    pub(super) fn open_till_the_end(&mut self) {
        let remaining = self.remaining();
        if self.character == TILDE {
            self.open(remaining, Stress::Strike);
            return;
        }
        match remaining.min(LONGEST_OPTIMISTIC) {
            1 => self.open(1, Stress::Emphasis),
            STRONG_LENGTH => self.open(STRONG_LENGTH, Stress::Strong),
            _ => {
                self.open(STRONG_LENGTH, Stress::Strong);
                self.open(1, Stress::Emphasis);
            }
        }
    }

    pub(super) fn withhold_the_rest(&mut self) -> bool {
        let rest = &mut self.roles[self.low..self.high];
        rest.fill(Role::Withheld);
        !rest.is_empty()
    }
}

pub(super) const fn is_delimiter(character: char) -> bool {
    matches!(character, STAR | UNDERSCORE | TILDE)
}

pub(super) const fn counts_as_run(character: char, length: usize) -> bool {
    character != TILDE || length == STRIKE_LENGTH
}

pub(super) const fn may_grow_into_a_run(character: char, length: usize) -> bool {
    character == TILDE && length < STRIKE_LENGTH
}

pub(super) const fn slot_of(character: char) -> usize {
    match character {
        STAR => 0,
        UNDERSCORE => 1,
        _ => 2,
    }
}

fn mark(roles: &mut [Role], role: Role) {
    if let Some((first, rest)) = roles.split_first_mut() {
        *first = role;
        rest.fill(Role::Hidden);
    }
}

fn side_of(character: Option<char>) -> Side {
    match character {
        None => Side::Space,
        Some(character) if character.is_whitespace() => Side::Space,
        Some(character) if character.is_alphanumeric() => Side::Other,
        Some(_) => Side::Punctuation,
    }
}

fn is_left_flanking(before: Side, after: Side) -> bool {
    after != Side::Space && (after != Side::Punctuation || before != Side::Other)
}

fn is_right_flanking(before: Side, after: Side) -> bool {
    before != Side::Space && (before != Side::Punctuation || after != Side::Other)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-transcript/markdown/inline/run.rs"]
mod tests;
