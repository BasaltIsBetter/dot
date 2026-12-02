use std::collections::BTreeSet;

use dot_api::Skill;
use serde_json::Value;

use crate::claude_code::listing::is_a_plain_name;

const SKILLS: &str = "skills";
const NAME: &str = "name";
const DESCRIPTION: &str = "description";
const TOKENS: &str = "tokens";
const STATE: &str = "state";
const LOCKED_BY: &str = "locked_by";
const MAY_BE_LISTED: [&str; 2] = ["on", "name-only"];
const MOST_LISTED: usize = 4_096;
const LONGEST_DESCRIPTION: usize = 1_024;
const WORD_GAP: char = ' ';

pub(super) fn skills_of(menu: &Value) -> Vec<Skill> {
    let mut seen = BTreeSet::new();
    menu.get(SKILLS)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(MOST_LISTED)
        .filter_map(skill_of)
        .filter(|skill| seen.insert(skill.name.clone()))
        .collect()
}

fn skill_of(entry: &Value) -> Option<Skill> {
    let name = entry
        .get(NAME)
        .and_then(Value::as_str)
        .filter(|name| is_a_plain_name(name))?;
    if entry.get(LOCKED_BY).is_some_and(|locked| !locked.is_null()) {
        return None;
    }
    let state = entry.get(STATE).and_then(Value::as_str);
    if state.is_some_and(|state| !MAY_BE_LISTED.contains(&state)) {
        return None;
    }
    let description = entry
        .get(DESCRIPTION)
        .and_then(Value::as_str)
        .map_or_else(String::new, one_line);
    let tokens = entry
        .get(TOKENS)
        .and_then(Value::as_u64)
        .unwrap_or_default();
    Some(Skill {
        name: name.to_owned(),
        description,
        tokens,
    })
}

fn one_line(text: &str) -> String {
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() {
            line.push(WORD_GAP);
        }
        line.push_str(word);
        if line.len() >= LONGEST_DESCRIPTION {
            line.truncate(line.floor_char_boundary(LONGEST_DESCRIPTION));
            break;
        }
    }
    line
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/catalog/skills.rs"]
mod tests;
