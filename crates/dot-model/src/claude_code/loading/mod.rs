use std::collections::BTreeSet;

use dot_api::LoadedSkill;
use serde::{Deserialize, Serialize};

use crate::claude_code::ClaudeCodeChat;
use crate::claude_code::listing::{MOST_KEPT, Offered, is_a_plain_name};
use crate::claude_code::tools::ToolResult;

const NOTE_GAP: &str = "\n\n";
const NAME_GAP: &str = ", ";
const CODE_MARK: char = '`';
const COMMAND_SIGN: char = '/';
const NOTE_START: &str = "Dot: the user loaded these skills into this conversation: ";
const NOTE_END: &str = ". Before you answer, load each of them with the Skill tool, one call per \
skill, then follow them from now on.";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct InContext(BTreeSet<String>);

impl InContext {
    pub(crate) fn holds(&self, name: &str) -> bool {
        self.0.contains(name)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    pub(crate) fn bounded(self) -> Self {
        Self(
            self.0
                .into_iter()
                .filter(|name| is_a_plain_name(name))
                .take(MOST_KEPT)
                .collect(),
        )
    }

    pub(crate) fn hear(
        &mut self,
        of_agent: Option<&str>,
        results: &[ToolResult],
        loaded_here: &mut Vec<String>,
    ) {
        if of_agent.is_some() {
            return;
        }
        for name in results.iter().filter_map(|result| result.skill.as_deref()) {
            if self.0.len() < MOST_KEPT {
                self.0.insert(name.to_owned());
            }
            loaded_here.push(name.to_owned());
        }
    }

    pub(crate) fn summarized(&mut self, loaded_here: &[String]) {
        self.0.retain(|name| loaded_here.contains(name));
    }
}

impl ClaudeCodeChat {
    pub(crate) fn load_skill(&mut self, name: &str, loaded: bool) {
        if !loaded {
            self.named.skills.remove(name);
            self.named.loaded.remove(name);
            return;
        }
        if !is_a_plain_name(name) {
            return;
        }
        for names in [&mut self.named.skills, &mut self.named.loaded] {
            if names.len() < MOST_KEPT {
                names.insert(name.to_owned());
            }
        }
    }

    pub(crate) fn loaded_skills(&self) -> Vec<LoadedSkill> {
        self.named
            .loaded
            .iter()
            .map(|name| LoadedSkill {
                name: name.clone(),
                in_context: self.in_context.holds(name),
            })
            .collect()
    }
}

pub(crate) fn waiting<'a>(
    loaded: &'a BTreeSet<String>,
    in_context: &InContext,
    offered: Option<&Offered>,
) -> Vec<&'a str> {
    loaded
        .iter()
        .map(String::as_str)
        .filter(|name| !in_context.holds(name))
        .filter(|name| offered.is_none_or(|offered| offered.skill(name).is_some()))
        .collect()
}

pub(crate) fn opens_with_a_command(typed: &str) -> bool {
    typed.trim_start().starts_with(COMMAND_SIGN)
}

pub(crate) fn ask_to_load(text: &mut String, waiting: &[&str]) {
    if waiting.is_empty() {
        return;
    }
    if !text.is_empty() {
        text.push_str(NOTE_GAP);
    }
    text.push_str(NOTE_START);
    for (index, name) in waiting.iter().enumerate() {
        if index > 0 {
            text.push_str(NAME_GAP);
        }
        text.push(CODE_MARK);
        text.push_str(name);
        text.push(CODE_MARK);
    }
    text.push_str(NOTE_END);
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/loading/mod.rs"]
mod tests;
