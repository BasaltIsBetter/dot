use dot_api::{Effort, Listing, Model, Summaries, Tuning};
use proptest::prelude::*;
use serde_json::json;

use super::*;
use crate::claude_code::Listings;

const MOST_LOADED: usize = 1_024;

fn chat_listing(skills: Listing) -> ClaudeCodeChat {
    let tuning = Tuning {
        model: Model::OPUS_5_5,
        effort: Effort::High,
        summaries: Summaries::LeftToClaude,
        compaction: dot_api::OutputCompaction::FULL,
        skills,
        agents: Listing::WhenNamed,
    };
    ClaudeCodeChat::new(Model::OPUS_5_5, Effort::High, None, None, None)
        .listing(Listings::of(&tuning))
}

fn loaded(name: &str, in_context: bool) -> LoadedSkill {
    LoadedSkill {
        name: name.to_owned(),
        in_context,
    }
}

fn launch(id: &str, skill: Option<&str>) -> ToolResult {
    ToolResult {
        id: id.to_owned(),
        is_error: false,
        detail: dot_api::Detail::Nothing,
        agent_tokens: None,
        in_background: false,
        change: None,
        skill: skill.map(str::to_owned),
    }
}

fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

fn in_context_of(names: &[&str]) -> InContext {
    let mut in_context = InContext::default();
    let results: Vec<ToolResult> = names.iter().map(|&name| launch(name, Some(name))).collect();
    in_context.hear(None, &results, &mut Vec::new());
    in_context
}

#[test]
fn loads_a_skill_and_unloads_it_again() {
    let mut chat = chat_listing(Listing::WhenNamed);

    chat.load_skill("simplify", true);
    chat.load_skill("rust-router", true);
    chat.load_skill("rust-router", true);
    assert_eq!(
        chat.loaded_skills(),
        [loaded("rust-router", false), loaded("simplify", false)]
    );

    chat.load_skill("rust-router", false);
    chat.load_skill("never-loaded", false);
    assert_eq!(chat.loaded_skills(), [loaded("simplify", false)]);
}

#[test]
fn lists_a_loaded_skill_to_claude_and_hides_it_once_unloaded() {
    let mut chat = chat_listing(Listing::WhenNamed);
    chat.named.skills.insert("named-in-a-prompt".to_owned());

    chat.load_skill("simplify", true);
    assert!(chat.named.skills.contains("simplify"));

    chat.load_skill("simplify", false);
    chat.load_skill("named-in-a-prompt", false);
    assert!(chat.named.skills.is_empty());
}

#[test]
fn loads_a_skill_whatever_claude_is_told_of() {
    let mut chat = chat_listing(Listing::Always);

    chat.load_skill("simplify", true);

    assert_eq!(chat.loaded_skills(), [loaded("simplify", false)]);
}

#[test]
fn loads_no_name_a_setting_could_not_hold() {
    let mut chat = chat_listing(Listing::WhenNamed);

    for name in ["", "two words", "x) Bash(rm"] {
        chat.load_skill(name, true);
    }

    assert_eq!(chat.loaded_skills(), []);
    assert!(chat.named.skills.is_empty());
}

#[test]
fn loads_at_most_1024_skills() {
    let mut chat = chat_listing(Listing::WhenNamed);

    for index in 0..1_100 {
        chat.load_skill(&format!("skill-{index}"), true);
    }

    assert_eq!(chat.loaded_skills().len(), MOST_LOADED);
    assert_eq!(chat.named.skills.len(), MOST_LOADED);
}

#[test]
fn tells_which_loaded_skills_claude_has_in_its_context() {
    let mut chat = chat_listing(Listing::WhenNamed);
    chat.load_skill("simplify", true);
    chat.load_skill("rust-router", true);

    chat.in_context = in_context_of(&["simplify", "loaded-by-claude-itself"]);

    assert_eq!(
        chat.loaded_skills(),
        [loaded("rust-router", false), loaded("simplify", true)]
    );
}

#[test]
fn starting_over_forgets_the_skills_loaded_and_what_claude_had() {
    let mut chat = chat_listing(Listing::WhenNamed);
    chat.load_skill("simplify", true);
    chat.in_context = in_context_of(&["simplify"]);

    chat.reset();

    assert_eq!(chat.loaded_skills(), []);
    assert!(chat.in_context.is_empty());
    assert!(chat.named.skills.is_empty());
}

#[test]
fn hears_the_skills_claude_code_loaded() {
    let mut in_context = InContext::default();
    let mut loaded_here = Vec::new();
    let results = [
        launch("toolu_1", None),
        launch("toolu_2", Some("rust-router")),
        launch("toolu_3", Some("simplify")),
    ];

    in_context.hear(None, &results, &mut loaded_here);

    assert!(in_context.holds("rust-router"));
    assert!(in_context.holds("simplify"));
    assert!(!in_context.holds("toolu_1"));
    assert!(!in_context.is_empty());
    assert_eq!(loaded_here, ["rust-router", "simplify"]);
}

#[test]
fn holds_at_most_1024_skills_but_remembers_each_launch_of_this_one() {
    let mut in_context = InContext::default();
    let mut loaded_here = Vec::new();
    let results: Vec<ToolResult> = (0..1_100)
        .map(|index| launch("toolu", Some(&format!("skill-{index}"))))
        .collect();

    in_context.hear(None, &results, &mut loaded_here);

    assert_eq!(in_context.0.len(), MOST_LOADED);
    assert_eq!(loaded_here.len(), 1_100);
}

#[test]
fn a_summary_keeps_only_what_this_launch_of_claude_code_loaded() {
    let mut in_context = in_context_of(&["loaded-before", "loaded-twice"]);
    let mut loaded_here = Vec::new();
    in_context.hear(
        None,
        &[
            launch("toolu_1", Some("loaded-twice")),
            launch("toolu_2", Some("loaded-now")),
        ],
        &mut loaded_here,
    );

    in_context.summarized(&loaded_here);

    assert!(!in_context.holds("loaded-before"));
    assert!(in_context.holds("loaded-twice"));
    assert!(in_context.holds("loaded-now"));
}

#[test]
fn forgets_everything_it_holds() {
    let mut in_context = in_context_of(&["simplify"]);

    in_context.clear();

    assert!(in_context.is_empty());
    assert!(!in_context.holds("simplify"));
}

#[test]
fn takes_back_only_plain_names_and_no_more_than_1024() {
    let mut kept: BTreeSet<String> = (0..1_100).map(|index| format!("skill-{index}")).collect();
    kept.insert("two words".to_owned());
    let in_context = InContext::deserialize(json!(kept)).unwrap();

    let bounded = in_context.bounded();

    assert_eq!(bounded.0.len(), MOST_LOADED);
    assert!(!bounded.holds("two words"));
    assert!(bounded.holds("skill-0"));
}

#[test]
fn waits_for_the_loaded_skills_claude_does_not_have() {
    let loaded = names(&["rust-router", "simplify", "tdd"]);
    let in_context = in_context_of(&["simplify"]);

    assert_eq!(waiting(&loaded, &in_context, None), ["rust-router", "tdd"]);
}

#[test]
fn leaves_out_a_loaded_skill_claude_code_no_longer_offers() {
    let loaded = names(&["rust-router", "uninstalled"]);
    let mut offered = Offered::of_initialize(&json!({"commands": [{"name": "rust-router"}]}));
    offered.add_menu(&json!({"skills": [{"name": "tdd", "advertised": false}]}));

    let waited = waiting(&loaded, &InContext::default(), Some(&offered));

    assert_eq!(waited, ["rust-router"]);
}

#[test]
fn asks_claude_to_load_the_skills_after_the_prompt() {
    let mut text = "Fix the parser".to_owned();

    ask_to_load(&mut text, &["rust-router", "simplify"]);

    assert_eq!(
        text,
        "Fix the parser\n\nDot: the user loaded these skills into this conversation: \
`rust-router`, `simplify`. Before you answer, load each of them with the Skill tool, one call \
per skill, then follow them from now on."
    );
}

#[test]
fn asks_nothing_when_no_skill_waits() {
    let mut text = "Fix the parser".to_owned();

    ask_to_load(&mut text, &[]);

    assert_eq!(text, "Fix the parser");
}

#[test]
fn asks_without_a_gap_after_a_prompt_of_images_only() {
    let mut text = String::new();

    ask_to_load(&mut text, &["tdd"]);

    assert!(text.starts_with("Dot: the user loaded these skills"));
    assert!(text.contains("`tdd`."));
}

#[test]
fn tells_a_prompt_that_opens_with_a_command() {
    assert!(opens_with_a_command("/compact"));
    assert!(opens_with_a_command("  /tdd write the parser"));
    assert!(!opens_with_a_command("look at /tmp/x"));
    assert!(!opens_with_a_command(""));
}

proptest! {
    #[test]
    fn keeps_the_prompt_and_names_each_skill_once(
        prompt in "\\PC{0,40}",
        skills in prop::collection::btree_set("[a-z][a-z0-9:-]{0,15}", 0..6),
    ) {
        let skills: Vec<&str> = skills.iter().map(String::as_str).collect();
        let mut text = prompt.clone();

        ask_to_load(&mut text, &skills);

        prop_assert!(text.starts_with(&prompt));
        for skill in &skills {
            let named = format!("`{skill}`");
            prop_assert_eq!(text.matches(&named).count(), 1);
        }
        prop_assert_eq!(text == prompt, skills.is_empty());
    }
}

#[test]
fn hears_nothing_an_agent_loaded_for_itself() {
    let mut in_context = InContext::default();
    let mut loaded_here = Vec::new();

    in_context.hear(
        Some("toolu_agent"),
        &[launch("toolu_1", Some("tdd"))],
        &mut loaded_here,
    );

    assert!(in_context.is_empty());
    assert_eq!(loaded_here, Vec::<String>::new());
}
