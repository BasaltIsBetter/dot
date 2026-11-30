use serde_json::json;

use super::*;

const WHEN_NAMED: Listings = Listings {
    skills: Listing::WhenNamed,
    agents: Listing::WhenNamed,
};

fn offered() -> Offered {
    let mut offered = Offered::of_initialize(&json!({
        "commands": [{"name": "simplify"}, {"name": "dataviz"}],
        "agents": [
            {"name": "reviewer"}, {"name": "planner"}, {"name": "general-purpose"},
            {"name": "Explore"}, {"name": "Plan"}, {"name": "statusline-setup"},
            {"name": "dot-reader"},
        ],
    }));
    offered.add_menu(&json!({"skills": [{"name": "m01-ownership", "advertised": false}]}));
    offered
}

fn named(skills: &[&str], agents: &[&str]) -> Named {
    Named {
        skills: skills.iter().map(|&name| name.to_owned()).collect(),
        agents: agents.iter().map(|&name| name.to_owned()).collect(),
        containers: false,
    }
}

#[test]
fn hides_every_skill_and_every_agent_of_the_user_until_named() {
    let settings = hidden(WHEN_NAMED, &offered(), &Named::default());

    assert_eq!(
        settings,
        Some(json!({
            "skillOverrides": {"dataviz": "off", "m01-ownership": "off", "simplify": "off"},
            "skillListingBudgetFraction": 1e-9,
            "permissions": {"deny": [
                "Agent(planner)", "Agent(reviewer)", "Agent(statusline-setup)",
            ]},
        }))
    );
}

#[test]
fn lists_again_what_the_conversation_named() {
    let named = named(&["simplify"], &["reviewer"]);

    let settings = hidden(WHEN_NAMED, &offered(), &named).unwrap();

    assert_eq!(
        settings["skillOverrides"],
        json!({"dataviz": "off", "m01-ownership": "off"})
    );
    assert_eq!(
        settings["permissions"]["deny"],
        json!(["Agent(planner)", "Agent(statusline-setup)"])
    );
}

#[test]
fn never_hides_claude_code_s_own_agents_nor_dot_s() {
    let settings = hidden(WHEN_NAMED, &offered(), &Named::default()).unwrap();
    let denied = settings["permissions"]["deny"].to_string();

    for kept in ["general-purpose", "Explore", "Plan", "dot-reader"] {
        assert!(!denied.contains(&format!("({kept})")), "{kept} in {denied}");
    }
}

#[test]
fn touches_only_what_is_listed_when_named() {
    let skills_only = Listings {
        skills: Listing::WhenNamed,
        agents: Listing::Always,
    };
    let agents_only = Listings {
        skills: Listing::Always,
        agents: Listing::WhenNamed,
    };

    let skills = hidden(skills_only, &offered(), &Named::default()).unwrap();
    let agents = hidden(agents_only, &offered(), &Named::default()).unwrap();

    assert!(skills.get("permissions").is_none());
    assert!(skills.get("skillOverrides").is_some());
    assert!(agents.get("skillOverrides").is_none());
    assert!(agents.get("skillListingBudgetFraction").is_none());
    assert!(agents.get("permissions").is_some());
}

#[test]
fn hides_nothing_when_everything_is_listed() {
    assert_eq!(
        hidden(Listings::ALWAYS, &offered(), &Named::default()),
        None
    );
}

#[test]
fn still_sets_the_budget_when_there_is_nothing_to_hide() {
    let settings = hidden(WHEN_NAMED, &Offered::default(), &Named::default()).unwrap();

    assert_eq!(
        settings,
        json!({
            "skillOverrides": {},
            "skillListingBudgetFraction": 1e-9,
            "permissions": {"deny": []},
        })
    );
}
