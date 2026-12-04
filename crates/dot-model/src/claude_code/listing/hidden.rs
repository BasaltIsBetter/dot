use dot_api::Listing;
use serde_json::{Map, Value, json};

use crate::claude_code::listing::offered::Offered;
use crate::claude_code::listing::{Listings, Named};
use crate::tool::READER;

const SKILL_OVERRIDES: &str = "skillOverrides";
const NAME_ONLY: &str = "name-only";
const LISTING_BUDGET: &str = "skillListingBudgetFraction";
const BUDGET_THAT_LISTS_NAMES_ALONE: f64 = 1e-9;
const PERMISSIONS: &str = "permissions";
const DENY: &str = "deny";
const AGENT_TOOL: &str = "Agent";
const NEVER_HIDDEN_AGENTS: [&str; 4] = ["general-purpose", "Explore", "Plan", READER];

pub(crate) fn hidden(listings: Listings, offered: &Offered, named: &Named) -> Option<Value> {
    let mut settings = Map::new();
    if listings.skills == Listing::WhenNamed {
        let overrides: Map<String, Value> = offered
            .skills()
            .filter(|skill| !named.skills.contains(*skill))
            .filter(|skill| !offered.is_closed_by_the_user(skill))
            .map(|skill| (skill.to_owned(), Value::from(NAME_ONLY)))
            .collect();
        settings.insert(SKILL_OVERRIDES.to_owned(), Value::Object(overrides));
        settings.insert(
            LISTING_BUDGET.to_owned(),
            Value::from(BUDGET_THAT_LISTS_NAMES_ALONE),
        );
    }
    if listings.agents == Listing::WhenNamed {
        let denied: Vec<String> = offered
            .agents()
            .filter(|agent| !named.agents.contains(*agent) && !NEVER_HIDDEN_AGENTS.contains(agent))
            .map(|agent| format!("{AGENT_TOOL}({agent})"))
            .collect();
        settings.insert(PERMISSIONS.to_owned(), json!({ DENY: denied }));
    }
    (!settings.is_empty()).then_some(Value::Object(settings))
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/listing/hidden.rs"]
mod tests;
