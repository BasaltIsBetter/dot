mod exchange;
mod hidden;
mod mentions;
mod offered;

use std::collections::BTreeSet;
use std::time::Duration;

use dot_api::{Listing, Tuning};
use serde::{Deserialize, Serialize};

use self::mentions::{AGENT_PREFIX, Mention, Sigil, mentions};
use self::offered::Typed;

pub(crate) use self::offered::{Offered, is_a_plain_name};

pub(crate) use self::exchange::{Inbox, Opening, ask, open};
pub(crate) use self::mentions::{Rewrite, rewritten};

pub(crate) const PATIENCE: Duration = Duration::from_secs(20);
pub(crate) const MOST_KEPT: usize = 1_024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Listings {
    pub(crate) skills: Listing,
    pub(crate) agents: Listing,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Named {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) skills: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) agents: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) containers: bool,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) loaded: BTreeSet<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Resolved<'a> {
    skills: Vec<&'a str>,
    agents: Vec<&'a str>,
    containers: bool,
    rewrites: Vec<(usize, Rewrite)>,
}

impl Listings {
    pub(crate) const ALWAYS: Self = Self {
        skills: Listing::Always,
        agents: Listing::Always,
    };

    pub(crate) const fn of(tuning: &Tuning) -> Self {
        Self {
            skills: tuning.skills,
            agents: tuning.agents,
        }
    }

    const fn hide_something(self) -> bool {
        matches!(self.skills, Listing::WhenNamed) || matches!(self.agents, Listing::WhenNamed)
    }
}

impl Named {
    pub(crate) fn is_empty(&self) -> bool {
        self.skills.is_empty()
            && self.agents.is_empty()
            && !self.containers
            && self.loaded.is_empty()
    }

    pub(crate) fn bounded(self) -> Self {
        let kept = |names: BTreeSet<String>| {
            names
                .into_iter()
                .filter(|name| is_a_plain_name(name))
                .take(MOST_KEPT)
                .collect()
        };
        Self {
            skills: kept(self.skills),
            agents: kept(self.agents),
            containers: self.containers,
            loaded: kept(self.loaded),
        }
    }

    pub(crate) fn only_loaded(&self) -> Self {
        Self {
            skills: self.loaded.clone(),
            loaded: self.loaded.clone(),
            ..Self::default()
        }
    }

    fn take(&mut self, resolved: Resolved<'_>) -> Vec<(usize, Rewrite)> {
        for (names, taken) in [
            (&mut self.skills, resolved.skills),
            (&mut self.agents, resolved.agents),
        ] {
            for name in taken {
                if names.len() < MOST_KEPT {
                    names.insert(name.to_owned());
                }
            }
        }
        self.containers |= resolved.containers;
        resolved.rewrites
    }
}

pub(crate) fn names_a_container(typed: &str, describes: &dyn Fn(&str) -> bool) -> bool {
    mentions(typed)
        .iter()
        .any(|mention| mention.sigil == Sigil::At && describes(mention.name))
}

fn resolve<'a>(
    mentioned: &[Mention<'a>],
    offered: &Offered,
    describes: &dyn Fn(&str) -> bool,
) -> Resolved<'a> {
    let mut resolved = Resolved::default();
    for mention in mentioned {
        let name = mention.name;
        if mention.sigil == Sigil::Slash {
            if offered.skill(name).is_some() {
                resolved.skills.push(name);
            }
            continue;
        }
        if offered.has_agent(name) {
            resolved.agents.push(name);
            resolved.rewrites.push((mention.at, Rewrite::AgentMention));
            continue;
        }
        if let Some(agent) = name.strip_prefix(AGENT_PREFIX)
            && offered.has_agent(agent)
        {
            resolved.agents.push(agent);
            continue;
        }
        if describes(name) {
            resolved.containers = true;
            continue;
        }
        match offered.skill(name) {
            Some(Typed::ByTheUser) => {
                resolved.skills.push(name);
                resolved.rewrites.push((mention.at, Rewrite::SkillCommand));
            }
            Some(Typed::ByClaudeOnly) => resolved.skills.push(name),
            None => {}
        }
    }
    resolved
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde hands the field to skip_serializing_if by reference"
)]
const fn is_false(value: &bool) -> bool {
    !*value
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/listing/mod.rs"]
mod tests;
