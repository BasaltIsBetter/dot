use std::sync::Arc;

use super::*;
use crate::skills::stock::tests::{read, skill};

#[test]
fn loading_sends_one_change_numbered_after_the_last() {
    let mut skills = read(&[("simplify", 70)]);

    let first = skills.load("simplify").unwrap();
    assert_eq!(skills.load("simplify"), None);
    let second = skills.unload("simplify").unwrap();

    assert_eq!((first.loaded, first.sequence), (true, 1));
    assert_eq!((second.loaded, second.sequence), (false, 2));
    assert_eq!(skills.unload("simplify"), None);
    assert_eq!(skills.loaded(), Vec::<String>::new());
}

#[test]
fn loading_again_only_what_is_loaded_out_of_claude_s_context() {
    let mut skills = read(&[]);
    skills.load("simplify");
    skills.hear(1, &[held("simplify", true)]);

    assert_eq!(
        skills.reload("simplify").map(|change| change.sequence),
        Some(2)
    );
    assert!(!skills.is_in_context("simplify"));
    assert_eq!(skills.reload("other"), None);
}

fn held(name: &str, in_context: bool) -> LoadedSkill {
    LoadedSkill {
        name: name.to_owned(),
        in_context,
    }
}

#[test]
fn hears_which_skills_are_loaded_keeping_the_order_of_loading() {
    let mut skills = read(&[]);
    skills.load("b");
    skills.load("a");

    skills.hear(2, &[held("a", true), held("b", false), held("c", true)]);
    assert_eq!(skills.loaded(), ["b", "a", "c"]);
    assert!(skills.is_in_context("a"));
    assert!(!skills.is_in_context("b"));
    assert!(skills.is_in_context("c"));

    skills.hear(2, &[held("c", false)]);
    assert_eq!(skills.loaded(), ["c"]);
    assert!(!skills.is_in_context("a"));
    assert!(!skills.is_in_context("c"));
}

#[test]
fn unloading_takes_the_skill_out_of_claude_s_context_at_once() {
    let mut skills = read(&[]);
    skills.load("a");
    skills.hear(1, &[held("a", true)]);

    skills.unload("a");

    assert!(!skills.is_in_context("a"));
}

#[test]
fn ignores_what_was_heard_before_the_last_change_arrived() {
    let mut skills = read(&[]);
    skills.load("a");
    skills.load("b");

    skills.hear(1, &[]);

    assert_eq!(skills.loaded(), ["a", "b"]);
}

#[test]
fn counts_the_tokens_of_the_loaded_skills_it_knows() {
    let mut skills = read(&[("a", 100), ("b", 20)]);
    skills.load("a");
    skills.load("unknown");

    assert_eq!(skills.tokens(), 100);
    assert_eq!(SessionSkills::new(None).tokens(), 0);
}

#[test]
fn reads_once_at_a_time_and_only_with_a_catalog() {
    struct Nothing;
    impl SkillCatalog for Nothing {
        fn skills(
            &self,
            _: &dot_api::Credential,
            _: &dot_api::Cancellation,
        ) -> Result<Vec<Skill>, dot_api::CatalogError> {
            Ok(Vec::new())
        }
    }
    let mut without = SessionSkills::new(None);
    assert!(without.begin_reading().is_none());

    let mut skills = SessionSkills::new(Some(Arc::new(Nothing)));
    assert!(skills.begin_reading().is_some());
    assert!(skills.is_reading());
    assert!(skills.begin_reading().is_none());
    skills.read(Ok(Vec::new()));
    assert!(!skills.is_reading());
    assert!(skills.begin_reading().is_some());
}

#[test]
fn a_failed_read_keeps_the_catalog_already_read() {
    let mut skills = read(&[("simplify", 70)]);

    skills.read(Err(Text::SkillsClaudeCodeSilent));

    assert_eq!(skills.failure(), Some(Text::SkillsClaudeCodeSilent));
    assert!(skills.catalog().is_some());
    skills.read(Ok(vec![skill("other", 1)]));
    assert_eq!(skills.failure(), None);
    assert!(skills.catalog().unwrap().entry("other").is_some());
}
