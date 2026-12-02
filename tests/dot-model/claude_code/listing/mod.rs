use dot_api::{Effort, Model, OutputCompaction, Summaries};
use serde_json::json;

use super::*;

const CONTAINER: &str = "builder";

fn offered() -> Offered {
    let mut offered = Offered::of_initialize(&json!({
        "commands": [{"name": "simplify"}, {"name": "twin"}],
        "agents": [{"name": "reviewer"}, {"name": "twin"}, {"name": "agent-smith"}, {"name": "builder"}],
    }));
    offered.add_menu(&json!({"skills": [{"name": "m01-ownership", "advertised": false}]}));
    offered
}

fn is_the_container(name: &str) -> bool {
    name == CONTAINER || name == "crane"
}

fn resolved(text: &str) -> Resolved<'_> {
    resolve(&mentions(text), &offered(), &is_the_container)
}

#[test]
fn names_an_agent_with_an_at_sign_and_has_claude_code_invoke_it() {
    let found = resolved("ask @reviewer to look");

    assert_eq!(found.agents, ["reviewer"]);
    assert_eq!(found.rewrites, [(4, Rewrite::AgentMention)]);
    assert_eq!(found.skills, [] as [&str; 0]);
}

#[test]
fn takes_claude_code_s_own_way_of_naming_an_agent_as_it_is() {
    let found = resolved("@agent-reviewer and @agent-smith");

    assert_eq!(found.agents, ["reviewer", "agent-smith"]);
    assert_eq!(found.rewrites, [(20, Rewrite::AgentMention)]);
}

#[test]
fn names_a_skill_with_a_slash_and_leaves_it_to_claude_code() {
    let found = resolved("/simplify then /m01-ownership");

    assert_eq!(found.skills, ["simplify", "m01-ownership"]);
    assert_eq!(found.rewrites, []);
}

#[test]
fn names_a_skill_with_an_at_sign_as_a_command_when_the_user_may_type_it() {
    let found = resolved("@simplify this, with @m01-ownership");

    assert_eq!(found.skills, ["simplify", "m01-ownership"]);
    assert_eq!(found.rewrites, [(0, Rewrite::SkillCommand)]);
}

#[test]
fn prefers_an_agent_then_a_container_then_a_skill() {
    let found = resolved("@twin @builder @crane");

    assert_eq!(found.agents, ["twin", "builder"]);
    assert_eq!(found.skills, [] as [&str; 0]);
    assert!(found.containers);
    assert_eq!(
        found.rewrites,
        [(0, Rewrite::AgentMention), (6, Rewrite::AgentMention)]
    );
}

#[test]
fn a_slash_never_names_an_agent_nor_a_container() {
    let found = resolved("/reviewer /crane /unknown @unknown");

    assert_eq!(found, Resolved::default());
}

#[test]
fn keeps_each_name_once_and_rewrites_each_mention() {
    let mut named = Named::default();

    let rewrites = named.take(resolved("@reviewer, @reviewer and /simplify"));

    assert_eq!(rewrites.len(), 2);
    assert_eq!(named.agents.len(), 1);
    assert_eq!(named.skills.len(), 1);
    assert!(!named.containers);
}

#[test]
fn remembers_a_container_once_named() {
    let mut named = Named::default();

    named.take(resolved("@crane please"));
    named.take(resolved("and now?"));

    assert!(named.containers);
}

#[test]
fn keeps_no_more_than_1024_names_of_each_kind() {
    let mut named = Named::default();
    let skills: Vec<String> = (0..1_100).map(|index| format!("skill-{index}")).collect();

    named.take(Resolved {
        skills: skills.iter().map(String::as_str).collect(),
        ..Resolved::default()
    });

    assert_eq!(named.skills.len(), 1_024);
}

#[test]
fn reads_back_only_plain_names_and_no_more_than_1024() {
    let mut agents: BTreeSet<String> = (0..1_100).map(|index| format!("a-{index:04}")).collect();
    agents.insert("x) Bash(rm".to_owned());
    let read = Named {
        skills: BTreeSet::from(["two words".to_owned(), "simplify".to_owned()]),
        agents,
        containers: true,
        loaded: BTreeSet::from(["x) Bash(rm".to_owned(), "tdd".to_owned()]),
    }
    .bounded();

    assert_eq!(read.skills, BTreeSet::from(["simplify".to_owned()]));
    assert_eq!(read.loaded, BTreeSet::from(["tdd".to_owned()]));
    assert_eq!(read.agents.len(), 1_024);
    assert!(!read.agents.contains("x) Bash(rm"));
    assert!(read.containers);
}

#[test]
fn writes_only_what_was_named() {
    let empty = Named::default();
    let named = Named {
        skills: BTreeSet::from(["simplify".to_owned()]),
        containers: true,
        ..Named::default()
    };

    assert!(empty.is_empty());
    assert!(!named.is_empty());
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));
    assert_eq!(
        serde_json::to_value(&named).unwrap(),
        json!({"skills": ["simplify"], "containers": true})
    );
    assert_eq!(
        serde_json::from_value::<Named>(json!({"skills": ["simplify"], "containers": true}))
            .unwrap(),
        named
    );
    assert!(
        !Named {
            containers: true,
            ..Named::default()
        }
        .is_empty()
    );
    assert!(
        !Named {
            agents: BTreeSet::from(["a".to_owned()]),
            ..Named::default()
        }
        .is_empty()
    );
    let loaded = Named {
        loaded: BTreeSet::from(["tdd".to_owned()]),
        ..Named::default()
    };
    assert!(!loaded.is_empty());
    assert_eq!(
        serde_json::to_value(&loaded).unwrap(),
        json!({"loaded": ["tdd"]})
    );
}

#[test]
fn keeps_only_the_loaded_skills_listed_when_the_session_is_lost() {
    let named = Named {
        skills: BTreeSet::from(["named-in-a-prompt".to_owned(), "tdd".to_owned()]),
        agents: BTreeSet::from(["reviewer".to_owned()]),
        containers: true,
        loaded: BTreeSet::from(["tdd".to_owned()]),
    };

    let kept = named.only_loaded();

    assert_eq!(
        kept,
        Named {
            skills: BTreeSet::from(["tdd".to_owned()]),
            loaded: BTreeSet::from(["tdd".to_owned()]),
            ..Named::default()
        }
    );
}

#[test]
fn finds_a_container_named_in_what_the_user_typed() {
    assert!(names_a_container("call @crane now", &is_the_container));
    assert!(!names_a_container(
        "call /crane or crane",
        &is_the_container
    ));
    assert!(!names_a_container("call @reviewer", &is_the_container));
}

#[test]
fn reads_the_listings_of_the_tuning() {
    let tuning = Tuning {
        model: Model::OPUS_5_5,
        effort: Effort::High,
        summaries: Summaries::WhenTheyPay,
        compaction: OutputCompaction::FULL,
        skills: Listing::WhenNamed,
        agents: Listing::Always,
    };

    let listings = Listings::of(&tuning);

    assert_eq!(listings.skills, Listing::WhenNamed);
    assert_eq!(listings.agents, Listing::Always);
    assert!(listings.hide_something());
    assert!(!Listings::ALWAYS.hide_something());
    assert!(
        Listings {
            skills: Listing::Always,
            agents: Listing::WhenNamed
        }
        .hide_something()
    );
}
