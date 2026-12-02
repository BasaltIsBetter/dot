use crate::skills::stock::{Catalog, Entry, Match, matched, search_order};

pub(crate) const SQUARE: f32 = 44.0;
pub(crate) const STAR_ZONE: f32 = 32.0;
const LIST_HEAD: f32 = 30.0;
const SECTION: f32 = 24.0;
const SECTION_GAP: f32 = 10.0;
pub(crate) const ROW_GAP: f32 = 14.0;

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
}

impl Column {
    pub(crate) fn square(&self) -> f32 {
        SQUARE * self.scale
    }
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

pub(crate) fn rows(
    candidates: &[Candidate<'_>],
    (scroll, flat): (usize, bool),
    column: &Column,
) -> (Vec<Row>, Vec<Header>) {
    let points = |value: f32| value * column.scale;
    let height = column.square();
    let mut rows = Vec::new();
    let mut headers: Vec<Header> = Vec::new();
    let mut top = column.top + points(LIST_HEAD);
    let mut section = None;
    for (item, candidate) in candidates.iter().enumerate().skip(scroll) {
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
        rows.push(Row { item, top, height });
        top += height + points(ROW_GAP);
    }
    (rows, headers)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/board/list.rs"]
mod tests;
