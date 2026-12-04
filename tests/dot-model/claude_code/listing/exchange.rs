use std::collections::{BTreeSet, VecDeque};

use serde_json::json;

use super::*;

const NOISE: &str = r#"{"type":"system","subtype":"status","status":"starting"}"#;
const WHEN_NAMED: Listings = Listings {
    skills: Listing::WhenNamed,
    agents: Listing::WhenNamed,
};

#[derive(Default)]
struct FakeClaudeCode {
    refused: Vec<&'static str>,
    silent: Vec<&'static str>,
    noisy: bool,
    asked: Vec<Value>,
    waiting: VecDeque<Vec<u8>>,
    aside: Vec<Vec<u8>>,
    broken: bool,
}

impl FakeClaudeCode {
    fn subtypes(&self) -> Vec<&str> {
        self.asked
            .iter()
            .map(|asked| asked["request"]["subtype"].as_str().unwrap())
            .collect()
    }

    fn settings(&self) -> Option<&Value> {
        self.asked
            .iter()
            .find(|asked| asked["request"]["subtype"] == "apply_flag_settings")
            .map(|asked| &asked["request"]["settings"])
    }

    fn answer(subtype: &str) -> Value {
        match subtype {
            "initialize" => json!({
                "commands": [{"name": "simplify"}, {"name": "compact", "builtin": true}],
                "agents": [{"name": "reviewer"}, {"name": "Explore"}],
            }),
            "get_skills_dialog" => {
                json!({"skills": [{"name": "m01-ownership", "advertised": false}]})
            }
            _ => json!({}),
        }
    }
}

impl Inbox for FakeClaudeCode {
    fn send(&mut self, line: &[u8]) -> io::Result<()> {
        if self.broken {
            return Err(io::Error::from(io::ErrorKind::BrokenPipe));
        }
        assert!(line.ends_with(b"\n"));
        let asked: Value = serde_json::from_slice(line).unwrap();
        assert_eq!(asked["type"], "control_request");
        let id = asked["request_id"].clone();
        let subtype = asked["request"]["subtype"].as_str().unwrap().to_owned();
        self.asked.push(asked);
        if self.silent.contains(&subtype.as_str()) {
            return Ok(());
        }
        if self.noisy {
            self.waiting.push_back(NOISE.as_bytes().to_vec());
            let other = json!({"type": "control_response", "response": {"subtype": "success", "request_id": "someone-else", "response": {}}});
            self.waiting.push_back(other.to_string().into_bytes());
        }
        let response = if self.refused.contains(&subtype.as_str()) {
            json!({"subtype": "error", "request_id": id, "error": "Unknown subtype"})
        } else {
            json!({"subtype": "success", "request_id": id, "response": Self::answer(&subtype)})
        };
        let line = json!({"type": "control_response", "response": response});
        self.waiting.push_back(line.to_string().into_bytes());
        Ok(())
    }

    fn next_line(&mut self) -> Option<Vec<u8>> {
        self.waiting.pop_front()
    }

    fn aside(&mut self, line: Vec<u8>) {
        self.aside.push(line);
    }
}

fn opened(
    listings: Listings,
    named: &mut Named,
    typed: &str,
    claude: &mut FakeClaudeCode,
) -> Vec<(usize, Rewrite)> {
    answered(listings, named, typed, claude).rewrites
}

fn answered(
    listings: Listings,
    named: &mut Named,
    typed: &str,
    claude: &mut FakeClaudeCode,
) -> Answered {
    let describes = |name: &str| name == "crane";
    let opening = Opening {
        listings,
        named,
        describes: &describes,
    };
    open(opening, typed, claude)
}

#[test]
fn asks_nothing_when_everything_is_listed_and_nothing_named() {
    let mut claude = FakeClaudeCode::default();

    let rewrites = opened(
        Listings::ALWAYS,
        &mut Named::default(),
        "fix /usr/bin and mail a@b.c",
        &mut claude,
    );

    assert_eq!(rewrites, []);
    assert_eq!(claude.asked, [] as [Value; 0]);
}

#[test]
fn asks_what_claude_code_has_then_hides_all_but_what_was_named() {
    let mut claude = FakeClaudeCode::default();
    let mut named = Named::default();

    let rewrites = opened(WHEN_NAMED, &mut named, "@reviewer, check this", &mut claude);

    assert_eq!(
        claude.subtypes(),
        ["initialize", "get_skills_dialog", "apply_flag_settings"]
    );
    assert_eq!(rewrites, [(0, Rewrite::AgentMention)]);
    assert_eq!(named.agents, BTreeSet::from(["reviewer".to_owned()]));
    assert_eq!(
        claude.settings(),
        Some(&json!({
            "skillOverrides": {"compact": "name-only", "m01-ownership": "name-only", "simplify": "name-only"},
            "skillListingBudgetFraction": 1e-9,
            "permissions": {"deny": []},
        }))
    );
}

#[test]
fn lists_from_then_on_what_an_earlier_prompt_named() {
    let mut claude = FakeClaudeCode::default();
    let mut named = Named::default();
    opened(WHEN_NAMED, &mut named, "/simplify it", &mut claude);

    let mut later = FakeClaudeCode::default();
    let rewrites = opened(WHEN_NAMED, &mut named, "and now?", &mut later);

    assert_eq!(rewrites, []);
    assert_eq!(
        later.settings().unwrap()["skillOverrides"],
        json!({"compact": "name-only", "m01-ownership": "name-only"})
    );
    assert_eq!(
        later.settings().unwrap()["permissions"]["deny"],
        json!(["Agent(reviewer)"])
    );
}

#[test]
fn opens_the_menu_only_when_skills_are_hidden() {
    let mut claude = FakeClaudeCode::default();
    let agents_only = Listings {
        skills: Listing::Always,
        agents: Listing::WhenNamed,
    };

    opened(agents_only, &mut Named::default(), "go", &mut claude);

    assert_eq!(claude.subtypes(), ["initialize", "apply_flag_settings"]);
    assert_eq!(
        claude.settings(),
        Some(&json!({"permissions": {"deny": ["Agent(reviewer)"]}}))
    );
}

#[test]
fn only_reads_the_names_when_everything_is_listed_but_a_prompt_names_one() {
    let mut claude = FakeClaudeCode::default();
    let mut named = Named::default();

    let rewrites = opened(
        Listings::ALWAYS,
        &mut named,
        "use @simplify and @crane",
        &mut claude,
    );

    assert_eq!(claude.subtypes(), ["initialize"]);
    assert_eq!(rewrites, [(4, Rewrite::SkillCommand)]);
    assert!(named.containers);
    assert_eq!(named.skills, BTreeSet::from(["simplify".to_owned()]));
}

#[test]
fn hides_nothing_when_claude_code_does_not_say_what_it_has() {
    let mut refused = FakeClaudeCode {
        refused: vec!["initialize"],
        ..FakeClaudeCode::default()
    };
    let mut silent = FakeClaudeCode {
        silent: vec!["initialize"],
        ..FakeClaudeCode::default()
    };
    let mut broken = FakeClaudeCode {
        broken: true,
        ..FakeClaudeCode::default()
    };
    let mut named = Named::default();

    for claude in [&mut refused, &mut silent, &mut broken] {
        let rewrites = opened(WHEN_NAMED, &mut named, "@reviewer", claude);

        assert_eq!(rewrites, []);
        assert!(claude.settings().is_none());
    }
    assert_eq!(named, Named::default());
}

#[test]
fn hides_the_skills_it_knows_when_the_menu_is_refused() {
    let mut claude = FakeClaudeCode {
        refused: vec!["get_skills_dialog"],
        ..FakeClaudeCode::default()
    };

    opened(WHEN_NAMED, &mut Named::default(), "go", &mut claude);

    assert_eq!(
        claude.settings().unwrap()["skillOverrides"],
        json!({"compact": "name-only", "simplify": "name-only"})
    );
}

#[test]
fn still_rewrites_the_prompt_when_the_settings_are_refused() {
    let mut claude = FakeClaudeCode {
        refused: vec!["apply_flag_settings"],
        ..FakeClaudeCode::default()
    };

    let rewrites = opened(WHEN_NAMED, &mut Named::default(), "@reviewer", &mut claude);

    assert_eq!(rewrites, [(0, Rewrite::AgentMention)]);
}

#[test]
fn hands_back_in_order_every_line_that_answers_something_else() {
    let mut claude = FakeClaudeCode {
        noisy: true,
        ..FakeClaudeCode::default()
    };

    opened(WHEN_NAMED, &mut Named::default(), "go", &mut claude);

    assert_eq!(claude.aside.len(), 6);
    assert_eq!(claude.aside[0], NOISE.as_bytes());
    assert!(String::from_utf8_lossy(&claude.aside[1]).contains("someone-else"));
    assert_eq!(claude.subtypes().len(), 3);
}

#[test]
fn tells_an_answer_to_its_own_request() {
    let id = "dot-listing-offered";
    let answered = br#"{"type":"control_response","response":{"subtype":"success","request_id":"dot-listing-offered","response":{"agents":[]}}}"#;
    let refused = br#"{"type":"control_response","response":{"subtype":"error","request_id":"dot-listing-offered","error":"no"}}"#;
    let other = br#"{"type":"control_response","response":{"subtype":"success","request_id":"another","response":{}}}"#;
    let request = br#"{"type":"control_request","request_id":"dot-listing-offered","request":{"subtype":"initialize"}}"#;

    assert_eq!(heard(answered, id), Heard::Answered(json!({"agents": []})));
    assert_eq!(heard(refused, id), Heard::Refused);
    assert_eq!(heard(other, id), Heard::SomethingElse);
    assert_eq!(heard(request, id), Heard::SomethingElse);
    assert_eq!(heard(b"not json", id), Heard::SomethingElse);
    assert_eq!(heard(NOISE.as_bytes(), id), Heard::SomethingElse);
}

#[test]
fn tells_every_skill_claude_code_offers_once_it_read_its_menu() {
    let mut claude = FakeClaudeCode::default();

    let every_skill = answered(WHEN_NAMED, &mut Named::default(), "go", &mut claude).every_skill;

    let every_skill = every_skill.unwrap();
    assert!(every_skill.skill("simplify").is_some());
    assert!(every_skill.skill("m01-ownership").is_some());
    assert!(every_skill.skill("uninstalled").is_none());
}

#[test]
fn does_not_tell_the_skills_without_their_menu() {
    let names_one = Listings {
        skills: Listing::Always,
        agents: Listing::WhenNamed,
    };
    let mut refused = FakeClaudeCode {
        refused: vec!["get_skills_dialog"],
        ..FakeClaudeCode::default()
    };
    let mut silent = FakeClaudeCode {
        refused: vec!["initialize"],
        ..FakeClaudeCode::default()
    };
    let mut every_listed = FakeClaudeCode::default();

    let without_menu = answered(WHEN_NAMED, &mut Named::default(), "go", &mut refused);
    let without_names = answered(WHEN_NAMED, &mut Named::default(), "go", &mut silent);
    let skills_listed = answered(names_one, &mut Named::default(), "go", &mut every_listed);
    let nothing_asked = answered(
        Listings::ALWAYS,
        &mut Named::default(),
        "go",
        &mut FakeClaudeCode::default(),
    );

    assert!(without_menu.every_skill.is_none());
    assert!(without_names.every_skill.is_none());
    assert!(skills_listed.every_skill.is_none());
    assert!(nothing_asked.every_skill.is_none());
}
