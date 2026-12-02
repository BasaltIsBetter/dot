mod family;
mod search;
mod session;
mod sprite;

use dot_api::Skill;

use crate::conversation::revealed;

use self::family::{families_of, shared_part, stem_of};
use self::sprite::sprites_of;

pub(crate) use self::family::{FAVORITES_COLOR, OTHERS_COLOR, family_color};
pub(crate) use self::search::{Match, matched, search_order};
pub(crate) use self::session::{Change, SessionSkills};
pub(crate) use self::sprite::{SPRITE_SIDE, Sprite};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) name: String,
    pub(crate) shown: String,
    pub(crate) about: String,
    pub(crate) tokens: u64,
    pub(crate) family: Option<usize>,
    pub(crate) shared: usize,
    pub(crate) sprite: Sprite,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Catalog {
    entries: Vec<Entry>,
    families: Vec<String>,
}

impl Catalog {
    pub(crate) fn of(mut skills: Vec<Skill>) -> Self {
        skills.sort_by(|first, second| first.name.cmp(&second.name));
        skills.dedup_by(|second, first| second.name == first.name);
        let families = families_of(skills.iter().map(|skill| skill.name.as_str()));
        let sprites = sprites_of(skills.iter().map(|skill| skill.name.as_str()));
        let entries = skills
            .into_iter()
            .zip(sprites)
            .map(|(skill, sprite)| {
                let family = stem_of(&skill.name)
                    .and_then(|stem| families.iter().position(|family| family == stem));
                let shown = revealed(&skill.name);
                let shared = family.map_or(0, |_| shared_part(&shown));
                Entry {
                    about: revealed(&skill.description),
                    name: skill.name,
                    shown,
                    tokens: skill.tokens,
                    family,
                    shared,
                    sprite,
                }
            })
            .collect();
        Self { entries, families }
    }

    pub(crate) fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub(crate) fn families(&self) -> &[String] {
        &self.families
    }

    pub(crate) fn entry(&self, name: &str) -> Option<&Entry> {
        self.entries
            .binary_search_by(|entry| entry.name.as_str().cmp(name))
            .ok()
            .map(|index| &self.entries[index])
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/stock/mod.rs"]
pub(crate) mod tests;
