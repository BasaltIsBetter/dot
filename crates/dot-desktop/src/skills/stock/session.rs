use std::sync::Arc;

use dot_api::{LoadedSkill, Skill, SkillCatalog, Text};

use crate::skills::stock::Catalog;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Change {
    pub(crate) name: String,
    pub(crate) loaded: bool,
    pub(crate) sequence: u64,
}

pub(crate) struct SessionSkills {
    source: Option<Arc<dyn SkillCatalog>>,
    catalog: Option<Catalog>,
    reading: bool,
    failure: Option<Text>,
    loaded: Vec<String>,
    in_context: Vec<String>,
    asked: u64,
}

impl SessionSkills {
    pub(crate) fn new(source: Option<Arc<dyn SkillCatalog>>) -> Self {
        Self {
            source,
            catalog: None,
            reading: false,
            failure: None,
            loaded: Vec::new(),
            in_context: Vec::new(),
            asked: 0,
        }
    }

    pub(crate) fn loaded(&self) -> &[String] {
        &self.loaded
    }

    pub(crate) fn is_loaded(&self, name: &str) -> bool {
        self.loaded.iter().any(|loaded| loaded == name)
    }

    pub(crate) fn is_in_context(&self, name: &str) -> bool {
        self.in_context.iter().any(|held| held == name)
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
        self.in_context.retain(|held| held != name);
        Some(self.change(name, false))
    }

    pub(crate) fn reload(&mut self, name: &str) -> Option<Change> {
        self.in_context.retain(|held| held != name);
        self.is_loaded(name).then(|| self.change(name, true))
    }

    pub(crate) fn hear(&mut self, through: u64, loaded: &[LoadedSkill]) {
        if through < self.asked {
            return;
        }
        let is_reported = |name: &String| loaded.iter().any(|skill| &skill.name == name);
        self.loaded.retain(is_reported);
        for skill in loaded {
            if !self.loaded.contains(&skill.name) {
                self.loaded.push(skill.name.clone());
            }
        }
        self.in_context = loaded
            .iter()
            .filter(|skill| skill.in_context)
            .map(|skill| skill.name.clone())
            .collect();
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

    fn change(&mut self, name: &str, loaded: bool) -> Change {
        self.asked += 1;
        Change {
            name: name.to_owned(),
            loaded,
            sequence: self.asked,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/stock/session.rs"]
mod tests;
