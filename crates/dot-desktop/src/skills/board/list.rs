use dot_transcript::to_f32;

use crate::skills::board::counted;
use crate::skills::stock::{Catalog, Entry, Match, matched, search_order};

pub(crate) const SQUARE_MIN: f32 = 12.0;
pub(crate) const SQUARE_MAX: f32 = 96.0;
const LIST_HEAD: f32 = 30.0;
const SECTION: f32 = 24.0;
const SECTION_GAP: f32 = 10.0;
pub(crate) const ROW_GAP: f32 = 14.0;
const ROW_MIN: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Section {
    Favorites,
    Family(usize),
    Others,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Candidate<'a> {
    pub(crate) entry: &'a Entry,
    pub(crate) section: Section,
    pub(crate) hits: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Row {
    pub(crate) item: usize,
    pub(crate) top: f32,
    pub(crate) side: f32,
    pub(crate) height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Header {
    pub(crate) section: Section,
    pub(crate) top: f32,
    pub(crate) count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Column {
    pub(crate) top: f32,
    pub(crate) bottom: f32,
    pub(crate) scale: f32,
    pub(crate) square_scale: f64,
}

pub(crate) fn candidates<'a>(
    catalog: &'a Catalog,
    (loaded, favorites): (&[String], &[String]),
    filter: &str,
) -> Vec<Candidate<'a>> {
    let is_favorite = |name: &str| favorites.iter().any(|favorite| favorite == name);
    let mut found: Vec<(Candidate<'a>, Match)> = catalog
        .entries()
        .iter()
        .filter(|entry| !loaded.contains(&entry.name))
        .filter_map(|entry| {
            let found = matched(&entry.shown, filter)?;
            let section = if is_favorite(&entry.name) {
                Section::Favorites
            } else {
                entry.family.map_or(Section::Others, Section::Family)
            };
            let candidate = Candidate {
                entry,
                section,
                hits: found.hits.clone(),
            };
            Some((candidate, found))
        })
        .collect();
    if filter.is_empty() {
        found.sort_by(|(first, _), (second, _)| {
            first
                .section
                .cmp(&second.section)
                .then(first.entry.name.cmp(&second.entry.name))
        });
    } else {
        found.sort_by(|(first, first_match), (second, second_match)| {
            search_order(
                (
                    first_match,
                    &first.entry.shown,
                    first.section == Section::Favorites,
                ),
                (
                    second_match,
                    &second.entry.shown,
                    second.section == Section::Favorites,
                ),
            )
        });
    }
    found.into_iter().map(|(candidate, _)| candidate).collect()
}

pub(crate) fn side_of(tokens: u64, column: &Column) -> f32 {
    let side = to_f32((counted(tokens) * column.square_scale).sqrt());
    side.max(SQUARE_MIN * column.scale)
}

pub(crate) fn rows(
    candidates: &[Candidate<'_>],
    (scroll, flat): (usize, bool),
    column: &Column,
) -> (Vec<Row>, Vec<Header>) {
    let points = |value: f32| value * column.scale;
    let mut rows = Vec::new();
    let mut headers: Vec<Header> = Vec::new();
    let mut top = column.top + points(LIST_HEAD);
    let mut section = None;
    for (item, candidate) in candidates.iter().enumerate().skip(scroll) {
        let side = side_of(candidate.entry.tokens, column);
        let height = side.max(points(ROW_MIN));
        let starts = !flat && section != Some(candidate.section);
        let space = if starts {
            let gap = if headers.is_empty() {
                0.0
            } else {
                points(SECTION_GAP)
            };
            gap + points(SECTION)
        } else {
            0.0
        };
        if top + space + height > column.bottom {
            break;
        }
        if starts {
            top += space - points(SECTION);
            let count = candidates
                .iter()
                .filter(|other| other.section == candidate.section)
                .count();
            headers.push(Header {
                section: candidate.section,
                top,
                count,
            });
            top += points(SECTION);
            section = Some(candidate.section);
        }
        rows.push(Row {
            item,
            top,
            side,
            height,
        });
        top += height + points(ROW_GAP);
    }
    (rows, headers)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/board/list.rs"]
mod tests;
