use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

const COMMANDS: &str = "commands";
const AGENTS: &str = "agents";
const SKILLS: &str = "skills";
const NAME: &str = "name";
const ADVERTISED: &str = "advertised";
const STATE: &str = "state";
const OPEN_TO_CLAUDE: [&str; 2] = ["on", "name-only"];
const MOST_LISTED: usize = 4_096;
const LONGEST_NAME: usize = 256;
const BREAKS_A_RULE: [char; 2] = ['(', ')'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Typed {
    ByTheUser,
    ByClaudeOnly,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Offered {
    skills: BTreeMap<String, Typed>,
    closed_by_the_user: BTreeSet<String>,
    agents: BTreeSet<String>,
}

impl Offered {
    pub(crate) fn of_initialize(response: &Value) -> Self {
        let mut offered = Self::default();
        for name in names(response, COMMANDS) {
            offered.skills.insert(name.to_owned(), Typed::ByTheUser);
        }
        offered.agents = names(response, AGENTS).map(str::to_owned).collect();
        offered
    }

    pub(crate) fn add_menu(&mut self, response: &Value) {
        for entry in entries(response, SKILLS) {
            let Some(name) = name_of(entry) else {
                continue;
            };
            let typed = if entry.get(ADVERTISED).and_then(Value::as_bool) == Some(true) {
                Typed::ByTheUser
            } else {
                Typed::ByClaudeOnly
            };
            self.skills.entry(name.to_owned()).or_insert(typed);
            let state = entry.get(STATE).and_then(Value::as_str);
            if state.is_some_and(|state| !OPEN_TO_CLAUDE.contains(&state)) {
                self.closed_by_the_user.insert(name.to_owned());
            }
        }
    }

    pub(crate) fn skill(&self, name: &str) -> Option<Typed> {
        self.skills.get(name).copied()
    }

    pub(crate) fn has_agent(&self, name: &str) -> bool {
        self.agents.contains(name)
    }

    pub(crate) fn skills(&self) -> impl Iterator<Item = &str> {
        self.skills.keys().map(String::as_str)
    }

    pub(crate) fn is_closed_by_the_user(&self, name: &str) -> bool {
        self.closed_by_the_user.contains(name)
    }

    pub(crate) fn agents(&self) -> impl Iterator<Item = &str> {
        self.agents.iter().map(String::as_str)
    }
}

pub(crate) fn is_a_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= LONGEST_NAME
        && !name.chars().any(|character| {
            character.is_whitespace()
                || character.is_control()
                || BREAKS_A_RULE.contains(&character)
        })
}

fn names<'a>(response: &'a Value, list: &str) -> impl Iterator<Item = &'a str> {
    entries(response, list).filter_map(name_of)
}

fn entries<'a>(response: &'a Value, list: &str) -> impl Iterator<Item = &'a Value> {
    response
        .get(list)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(MOST_LISTED)
}

fn name_of(entry: &Value) -> Option<&str> {
    entry
        .get(NAME)
        .and_then(Value::as_str)
        .filter(|name| is_a_plain_name(name))
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/listing/offered.rs"]
mod tests;
