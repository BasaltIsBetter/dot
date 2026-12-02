mod frame;
mod label;
mod list;
mod squarify;

use dot_transcript::to_f32;

use crate::canvas::Layout;
use crate::skills::stock::Catalog;

pub(crate) use self::frame::Frame;
pub(crate) use self::label::{Amount, Label, fitted};
pub(crate) use self::list::{
    Candidate, Column, Header, ROW_GAP, Row, SQUARE_MAX, Section, candidates, rows, side_of,
};
pub(crate) use self::squarify::{Area, squarify};

const ROW_REACH: f32 = 20.0;
pub(crate) const BLOCK_GAP: f32 = 2.0;
const SKILL_TILE_SHARE: f64 = 0.14;
const SKILL_ZONE_MAX_SHARE: f64 = 0.5;
const UNKNOWN_SYSTEM: f64 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Context {
    pub(crate) used: u64,
    pub(crate) base: u64,
    pub(crate) window: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    System,
    Skill(usize),
    Conversation,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Block {
    pub(crate) part: Part,
    pub(crate) area: Area,
    pub(crate) tokens: u64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Shown<'a> {
    pub(crate) catalog: Option<&'a Catalog>,
    pub(crate) loaded: &'a [String],
    pub(crate) favorites: &'a [String],
    pub(crate) context: Context,
    pub(crate) exchanges: u64,
}

#[derive(Debug)]
pub(crate) struct Board<'a> {
    pub(crate) frame: Frame,
    pub(crate) blocks: Vec<Block>,
    pub(crate) candidates: Vec<Candidate<'a>>,
    pub(crate) rows: Vec<Row>,
    pub(crate) headers: Vec<Header>,
    pub(crate) column: Column,
    pub(crate) shrink: Option<f64>,
}

impl<'a> Board<'a> {
    pub(crate) fn of(layout: &Layout, shown: &Shown<'a>, (filter, scroll): (&str, usize)) -> Self {
        let frame = Frame::of(layout);
        let context = shown.context;
        let known = context.used > 0;
        let system = if known {
            counted(context.base.min(context.used))
        } else {
            UNKNOWN_SYSTEM
        };
        let conversation = if known && shown.exchanges > 0 {
            counted(context.used.saturating_sub(context.base))
        } else {
            0.0
        };
        let share = zone_share(shown.loaded.len());
        let others = system + conversation;
        let values = [system, others * share / (1.0 - share), conversation];
        let blocks = blocks_in(&frame, values, shown);

        let area = f64::from(frame.map.width) * f64::from(frame.map.height);
        let map_scale = area * (1.0 - share) / others.max(UNKNOWN_SYSTEM);
        let largest = shown
            .catalog
            .and_then(|catalog| catalog.entries().iter().map(|entry| entry.tokens).max())
            .unwrap_or_default()
            .max(1);
        let biggest_square = f64::from(frame.points(SQUARE_MAX)).powi(2) / counted(largest);
        let square_scale = if known {
            map_scale.min(biggest_square)
        } else {
            biggest_square
        };
        let shrink = (known && map_scale > square_scale).then(|| map_scale / square_scale);
        let column = Column {
            top: frame.whole.top,
            bottom: frame.whole.bottom(),
            scale: frame.scale,
            square_scale,
        };
        let candidates = shown.catalog.map_or_else(Vec::new, |catalog| {
            candidates(catalog, (shown.loaded, shown.favorites), filter)
        });
        let (rows, headers) = rows(&candidates, (scroll, !filter.is_empty()), &column);
        Self {
            frame,
            blocks,
            candidates,
            rows,
            headers,
            column,
            shrink,
        }
    }

    pub(crate) fn block_at(&self, at: [f32; 2]) -> Option<&Block> {
        self.blocks.iter().find(|block| block.area.holds(at))
    }

    pub(crate) fn row_at(&self, [x, y]: [f32; 2]) -> Option<&Row> {
        let [left, right] = self.frame.list;
        if x < left - self.frame.points(ROW_REACH) || x > right {
            return None;
        }
        let reach = self.frame.points(ROW_GAP) / 2.0;
        self.rows
            .iter()
            .find(|row| (row.top - reach..=row.top + row.height + reach).contains(&y))
    }

    pub(crate) fn holds_in_map(&self, at: [f32; 2]) -> bool {
        self.frame.whole.holds(at)
    }
}

pub(crate) fn counted(tokens: u64) -> f64 {
    f64::from(u32::try_from(tokens).unwrap_or(u32::MAX))
}

fn zone_share(loaded: usize) -> f64 {
    if loaded == 0 {
        return 0.0;
    }
    let count = f64::from(u32::try_from(loaded).unwrap_or(u32::MAX));
    (SKILL_TILE_SHARE * count.sqrt()).min(SKILL_ZONE_MAX_SHARE)
}

fn blocks_in(frame: &Frame, values: [f64; 3], shown: &Shown<'_>) -> Vec<Block> {
    let parts = [Part::System, Part::Skill(0), Part::Conversation];
    let tokens_of = |name: &String| {
        shown
            .catalog
            .and_then(|catalog| catalog.entry(name))
            .map_or(0, |entry| entry.tokens)
    };
    let mut blocks = Vec::new();
    for (index, area) in squarify(&values, frame.map) {
        match parts[index] {
            Part::Skill(_) => {
                let tiles = vec![1.0; shown.loaded.len()];
                blocks.extend(
                    squarify(&tiles, area)
                        .into_iter()
                        .map(|(skill, area)| Block {
                            part: Part::Skill(skill),
                            area,
                            tokens: tokens_of(&shown.loaded[skill]),
                        }),
                );
            }
            Part::System => blocks.push(Block {
                part: Part::System,
                area,
                tokens: shown.context.base.min(shown.context.used),
            }),
            Part::Conversation => blocks.push(Block {
                part: Part::Conversation,
                area,
                tokens: shown.context.used.saturating_sub(shown.context.base),
            }),
        }
    }
    blocks
}

pub(crate) fn whole_share(part: u64, whole: u64) -> f32 {
    if whole == 0 {
        return 0.0;
    }
    to_f32((counted(part) / counted(whole)).min(1.0))
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/board/mod.rs"]
pub(crate) mod tests;
