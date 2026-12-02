use proptest::prelude::*;
use serde_json::json;

use super::*;

fn skill(name: &str, description: &str, tokens: u64) -> Skill {
    Skill {
        name: name.to_owned(),
        description: description.to_owned(),
        tokens,
    }
}

#[test]
fn keeps_the_skills_claude_code_may_list_with_what_they_cost() {
    let menu = json!({"skills": [
        {
            "name": "rust-router",
            "display_name": "rust-router",
            "description": "Routes every Rust question.",
            "source": "user",
            "tokens": 321,
            "state": "on",
            "advertised": true,
            "handles": {"unqualified_name": "rust-router", "bare_name_reserved": false},
        },
        {
            "name": "anthropic-skills:pdf",
            "display_name": "pdf",
            "description": "Reads PDF files.",
            "source": "claude.ai sync",
            "tokens": 48,
            "state": "name-only",
            "advertised": true,
        },
    ]});

    assert_eq!(
        skills_of(&menu),
        [
            skill("rust-router", "Routes every Rust question.", 321),
            skill("anthropic-skills:pdf", "Reads PDF files.", 48),
        ]
    );
}

#[test]
fn leaves_out_what_a_plugin_or_an_author_keeps_as_it_is() {
    let menu = json!({"skills": [
        {"name": "figma:figma-use", "tokens": 200, "state": "on", "locked_by": "plugin"},
        {"name": "deploy", "tokens": 90, "state": "user-invocable-only", "locked_by": "author"},
        {"name": "simplify", "tokens": 70, "state": "on", "locked_by": null},
    ]});

    assert_eq!(skills_of(&menu), [skill("simplify", "", 70)]);
}

#[test]
fn leaves_out_skills_the_user_turned_off_or_kept_for_typing() {
    let menu = json!({"skills": [
        {"name": "off", "state": "off"},
        {"name": "typed", "state": "user-invocable-only"},
        {"name": "unknown", "state": "sideways"},
        {"name": "on", "state": "on"},
        {"name": "named", "state": "name-only"},
        {"name": "stateless"},
    ]});

    let names: Vec<String> = skills_of(&menu)
        .into_iter()
        .map(|skill| skill.name)
        .collect();

    assert_eq!(names, ["on", "named", "stateless"]);
}

#[test]
fn skips_a_name_no_setting_could_hold_and_keeps_each_name_once() {
    let menu = json!({"skills": [
        {"name": ""},
        {"name": "two words"},
        {"name": "x) Bash(rm"},
        {"name": 3},
        {"description": "no name"},
        {"name": "twice", "tokens": 1},
        {"name": "twice", "tokens": 2},
    ]});

    assert_eq!(skills_of(&menu), [skill("twice", "", 1)]);
}

#[test]
fn writes_the_description_on_one_line_within_1024_bytes() {
    let long = "é".repeat(700);
    let menu = json!({"skills": [
        {"name": "spread", "description": "  Reads\n\tfiles,  then\r\nanswers.  "},
        {"name": "long", "description": long},
        {"name": "odd", "description": 4},
    ]});

    let skills = skills_of(&menu);

    assert_eq!(skills[0].description, "Reads files, then answers.");
    assert_eq!(skills[1].description.len(), 1_024);
    assert!(skills[1].description.chars().all(|letter| letter == 'é'));
    assert_eq!(skills[2].description, "");
}

#[test]
fn a_skill_whose_cost_is_unknown_costs_nothing() {
    let menu = json!({"skills": [
        {"name": "missing"},
        {"name": "negative", "tokens": -4},
        {"name": "text", "tokens": "12"},
    ]});

    assert!(skills_of(&menu).iter().all(|skill| skill.tokens == 0));
}

#[test]
fn reads_nothing_from_an_answer_of_another_shape() {
    for menu in [
        json!(null),
        json!([]),
        json!({"skills": "simplify"}),
        json!({"skills": {"name": "simplify"}}),
        json!({"commands": [{"name": "simplify"}]}),
    ] {
        assert_eq!(skills_of(&menu), Vec::new(), "{menu}");
    }
}

#[test]
fn reads_no_more_than_4096_skills() {
    let skills: Vec<Value> = (0..5_000)
        .map(|index| json!({ "name": format!("skill-{index}") }))
        .collect();

    assert_eq!(skills_of(&json!({ "skills": skills })).len(), 4_096);
}

proptest! {
    #[test]
    fn keeps_plain_names_once_and_descriptions_on_one_bounded_line(
        entries in prop::collection::vec(("\\PC{0,12}", "\\PC{0,40}", any::<u64>(), 0..4_usize), 0..20),
    ) {
        let states = ["on", "name-only", "off", "user-invocable-only"];
        let menu = json!({"skills": entries.iter().map(|(name, description, tokens, state)| json!({
            "name": name,
            "description": description,
            "tokens": tokens,
            "state": states[*state],
        })).collect::<Vec<_>>()});

        let skills = skills_of(&menu);

        let mut names = BTreeSet::new();
        for skill in &skills {
            prop_assert!(is_a_plain_name(&skill.name));
            prop_assert!(names.insert(skill.name.clone()));
            prop_assert!(skill.description.len() <= 1_024);
            prop_assert!(skill.description.chars().all(|letter| letter == ' ' || !letter.is_whitespace()));
            prop_assert!(!skill.description.contains("  "));
            prop_assert!(!skill.description.starts_with(' ') && !skill.description.ends_with(' '));
        }
    }
}
