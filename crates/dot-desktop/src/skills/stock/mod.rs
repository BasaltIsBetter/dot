mod family;
mod search;
mod sprite;

use std::sync::Arc;

use dot_api::{Skill, SkillCatalog, Text};

use crate::conversation::revealed;

use self::family::{families_of, shared_part, stem_of};
use self::sprite::sprites_of;

pub(crate) use self::family::{FAVORITES_COLOR, OTHERS_COLOR, family_color};
pub(crate) use self::search::{Match, matched, search_order};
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Change {
    pub(crate) name: String,
    pub(crate) listed: bool,
    pub(crate) sequence: u64,
}

pub(crate) struct SessionSkills {
    source: Option<Arc<dyn SkillCatalog>>,
    catalog: Option<Catalog>,
    reading: bool,
    failure: Option<Text>,
    loaded: Vec<String>,
    asked: u64,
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

impl SessionSkills {
    pub(crate) fn new(source: Option<Arc<dyn SkillCatalog>>) -> Self {
        Self {
            source,
            catalog: None,
            reading: false,
            failure: None,
            loaded: Vec::new(),
            asked: 0,
        }
    }

    pub(crate) fn loaded(&self) -> &[String] {
        &self.loaded
    }

    pub(crate) fn is_loaded(&self, name: &str) -> bool {
        self.loaded.iter().any(|loaded| loaded == name)
    }

    pub(crate) const fn catalog(&self) -> Option<&Catalog> {
        self.catalog.as_ref()
    }

    pub(crate) const fn failure(&self) -> Option<Text> {
        self.failure
    }

    pub(crate) const fn is_reading(&self) -> bool {
        self.reading
    }

    pub(crate) fn tokens(&self) -> u64 {
        let Some(catalog) = &self.catalog else {
            return 0;
        };
        self.loaded
            .iter()
            .filter_map(|name| catalog.entry(name))
            .map(|entry| entry.tokens)
            .sum()
    }

    pub(crate) fn load(&mut self, name: &str) -> Option<Change> {
        if self.is_loaded(name) {
            return None;
        }
        self.loaded.push(name.to_owned());
        Some(self.change(name, true))
    }

    pub(crate) fn unload(&mut self, name: &str) -> Option<Change> {
        let at = self.loaded.iter().position(|loaded| loaded == name)?;
        self.loaded.remove(at);
        Some(self.change(name, false))
    }

    pub(crate) fn relist(&mut self, name: &str) -> Option<Change> {
        self.is_loaded(name).then(|| self.change(name, true))
    }

    pub(crate) fn hear(&mut self, through: u64, listed: &[String]) {
        if through < self.asked {
            return;
        }
        self.loaded.retain(|name| listed.contains(name));
        for name in listed {
            if !self.loaded.contains(name) {
                self.loaded.push(name.clone());
            }
        }
    }

    pub(crate) fn begin_reading(&mut self) -> Option<Arc<dyn SkillCatalog>> {
        if self.reading {
            return None;
        }
        let source = Arc::clone(self.source.as_ref()?);
        self.reading = true;
        Some(source)
    }

    pub(crate) fn read(&mut self, read: Result<Vec<Skill>, Text>) {
        self.reading = false;
        match read {
            Ok(skills) => {
                self.catalog = Some(Catalog::of(skills));
                self.failure = None;
            }
            Err(failure) => self.failure = Some(failure),
        }
    }

    fn change(&mut self, name: &str, listed: bool) -> Change {
        self.asked += 1;
        Change {
            name: name.to_owned(),
            listed,
            sequence: self.asked,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/stock/mod.rs"]
pub(crate) mod tests;
