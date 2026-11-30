use proptest::prelude::*;
use serde_json::json;

use super::*;

fn initialize() -> Value {
    json!({
        "commands": [
            {"name": "simplify", "description": "Simplify", "argumentHint": ""},
            {"name": "compact", "description": "Compact", "argumentHint": "", "builtin": true},
        ],
        "agents": [
            {"name": "reviewer", "description": "Reviews"},
            {"name": "Explore", "description": "Searches", "model": "haiku"},
        ],
        "output_style": "default",
    })
}

#[test]
fn reads_the_commands_the_user_types_and_the_agents() {
    let offered = Offered::of_initialize(&initialize());

    assert_eq!(offered.skill("simplify"), Some(Typed::ByTheUser));
    assert_eq!(offered.skill("compact"), Some(Typed::ByTheUser));
    assert_eq!(offered.skill("reviewer"), None);
    assert!(offered.has_agent("reviewer"));
    assert!(offered.has_agent("Explore"));
    assert!(!offered.has_agent("explore"));
    assert_eq!(
        offered.skills().collect::<Vec<_>>(),
        ["compact", "simplify"]
    );
    assert_eq!(
        offered.agents().collect::<Vec<_>>(),
        ["Explore", "reviewer"]
    );
}

#[test]
fn adds_the_skills_only_claude_may_use_from_the_menu() {
    let mut offered = Offered::of_initialize(&initialize());

    offered.add_menu(&json!({"skills": [
        {"name": "m01-ownership", "source": "user", "tokens": 98, "advertised": false},
        {"name": "simplify", "source": "user", "advertised": false},
        {"name": "figma:figma-use", "source": "plugin", "advertised": true},
        {"name": "no-flag", "source": "user"},
    ]}));

    assert_eq!(offered.skill("m01-ownership"), Some(Typed::ByClaudeOnly));
    assert_eq!(offered.skill("simplify"), Some(Typed::ByTheUser));
    assert_eq!(offered.skill("figma:figma-use"), Some(Typed::ByTheUser));
    assert_eq!(offered.skill("no-flag"), Some(Typed::ByClaudeOnly));
}

#[test]
fn reads_nothing_from_an_answer_of_another_shape() {
    for answer in [
        json!(null),
        json!([]),
        json!({"commands": "simplify", "agents": {"name": "reviewer"}}),
        json!({"commands": [{"title": "simplify"}, {"name": 3}], "agents": [null, "reviewer"]}),
    ] {
        let mut offered = Offered::of_initialize(&answer);
        offered.add_menu(&answer);

        assert_eq!(offered, Offered::default(), "{answer}");
    }
}

#[test]
fn skips_a_name_no_setting_or_rule_could_hold() {
    let offered = Offered::of_initialize(&json!({"agents": [
        {"name": ""},
        {"name": "two words"},
        {"name": "x) Bash(rm"},
        {"name": "tab\there"},
        {"name": "a".repeat(257)},
        {"name": "a".repeat(256)},
        {"name": "plugin:agent"},
    ]}));

    assert_eq!(
        offered.agents().map(str::len).collect::<Vec<_>>(),
        [256, "plugin:agent".len()]
    );
}

#[test]
fn reads_no_more_than_4096_entries_of_a_list() {
    let agents: Vec<Value> = (0..5_000)
        .map(|index| json!({ "name": format!("agent-{index}") }))
        .collect();

    let offered = Offered::of_initialize(&json!({ "agents": agents }));

    assert_eq!(offered.agents().count(), 4_096);
}

#[test]
fn tells_a_plain_name() {
    assert!(is_a_plain_name("figma:figma-use"));
    assert!(is_a_plain_name("v1.2_agent-x"));
    assert!(!is_a_plain_name(""));
    assert!(!is_a_plain_name("a b"));
    assert!(!is_a_plain_name("a(b"));
    assert!(!is_a_plain_name("a)b"));
    assert!(!is_a_plain_name("a\u{0}b"));
    assert!(!is_a_plain_name(&"a".repeat(257)));
}

proptest! {
    #[test]
    fn keeps_only_plain_names_from_any_answer(names in prop::collection::vec("\\PC{0,12}", 0..20)) {
        let entries: Vec<Value> = names.iter().map(|name| json!({ "name": name })).collect();
        let answer = json!({ "commands": entries, "agents": entries, "skills": entries });
        let mut offered = Offered::of_initialize(&answer);
        offered.add_menu(&answer);

        for name in offered.skills().chain(offered.agents()) {
            prop_assert!(is_a_plain_name(name));
            prop_assert!(names.iter().any(|given| given == name));
        }
    }
}
