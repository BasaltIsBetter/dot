use std::collections::BTreeSet;

pub(crate) const SPRITE_SIDE: usize = 8;
const HALF: usize = SPRITE_SIDE / 2;
const INNERMOST: usize = HALF - 1;
const FEWEST_FILLED: u32 = 12;
const MOST_FILLED: u32 = 22;
const MOST_EMPTY_ROWS: usize = 1;
const MOST_TRIES: usize = 1_000;
const FNV_OFFSET: u32 = 2_166_136_261;
const FNV_PRIME: u32 = 16_777_619;
const HALF_CHANCE: u32 = 1 << 31;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Sprite {
    rows: [u8; SPRITE_SIDE],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub(crate) row: usize,
    pub(crate) start: usize,
    pub(crate) length: usize,
}

struct Dice {
    state: u32,
}

impl Sprite {
    pub(crate) const fn is_filled(self, column: usize, row: usize) -> bool {
        column < SPRITE_SIDE && row < SPRITE_SIDE && self.rows[row] & (1 << column) != 0
    }

    pub(crate) fn runs(self) -> impl Iterator<Item = Run> {
        let mut row = 0;
        let mut column = 0;
        std::iter::from_fn(move || {
            while row < SPRITE_SIDE {
                while column < SPRITE_SIDE && !self.is_filled(column, row) {
                    column += 1;
                }
                if column < SPRITE_SIDE {
                    let start = column;
                    while self.is_filled(column, row) {
                        column += 1;
                    }
                    return Some(Run {
                        row,
                        start,
                        length: column - start,
                    });
                }
                row += 1;
                column = 0;
            }
            None
        })
    }

    fn mirrored(dice: &mut Dice) -> Self {
        let mut rows = [0; SPRITE_SIDE];
        for row in &mut rows {
            for column in 0..HALF {
                if dice.heads() {
                    *row |= (1 << column) | (1 << (SPRITE_SIDE - 1 - column));
                }
            }
        }
        Self { rows }
    }

    fn is_balanced(self) -> bool {
        let half_mask = (1_u8 << HALF) - 1;
        let filled: u32 = self
            .rows
            .iter()
            .map(|row| (row & half_mask).count_ones())
            .sum();
        let empty_rows = self.rows.iter().filter(|row| row.count_ones() == 0).count();
        (FEWEST_FILLED..=MOST_FILLED).contains(&filled)
            && empty_rows <= MOST_EMPTY_ROWS
            && self.rows.iter().any(|row| row & (1 << INNERMOST) != 0)
    }
}

impl Dice {
    fn of(name: &str) -> Self {
        let seed = name.chars().fold(FNV_OFFSET, |hash, letter| {
            (hash ^ u32::from(letter)).wrapping_mul(FNV_PRIME)
        });
        Self {
            state: if seed == 0 { 1 } else { seed },
        }
    }

    fn heads(&mut self) -> bool {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        self.state < HALF_CHANCE
    }
}

pub(crate) fn sprites_of<'a>(names: impl Iterator<Item = &'a str>) -> Vec<Sprite> {
    let mut taken = BTreeSet::new();
    names
        .map(|name| {
            let mut dice = Dice::of(name);
            let mut sprite = Sprite::mirrored(&mut dice);
            for _ in 0..MOST_TRIES {
                if sprite.is_balanced() && !taken.contains(&sprite) {
                    break;
                }
                sprite = Sprite::mirrored(&mut dice);
            }
            taken.insert(sprite);
            sprite
        })
        .collect()
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/stock/sprite.rs"]
mod tests;
