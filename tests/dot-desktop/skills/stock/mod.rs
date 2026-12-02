use super::*;

pub(crate) fn skill(name: &str, tokens: u64) -> Skill {
    Skill {
        name: name.to_owned(),
        description: format!("What {name} does."),
        tokens,
    }
}

pub(crate) fn read(names: &[(&str, u64)]) -> SessionSkills {
    let mut skills = SessionSkills::new(None);
    skills.read(Ok(names
        .iter()
        .map(|&(name, tokens)| skill(name, tokens))
        .collect()));
    skills
}

#[test]
fn a_catalog_keeps_each_skill_once_in_the_order_of_their_names() {
    let catalog = Catalog::of(vec![
        skill("simplify", 70),
        skill("rust-router", 300),
        skill("simplify", 9),
    ]);

    let names: Vec<&str> = catalog
        .entries()
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(names, ["rust-router", "simplify"]);
    assert_eq!(
        catalog.entry("simplify").map(|entry| entry.tokens),
        Some(70)
    );
    assert!(catalog.entry("missing").is_none());
}

#[test]
fn a_catalog_tells_the_family_and_what_it_shares() {
    let catalog = Catalog::of(vec![
        skill("rust-router", 1),
        skill("rust-learner", 1),
        skill("simplify", 1),
    ]);

    let router = catalog.entry("rust-router").unwrap();
    assert_eq!(catalog.families(), ["rust"]);
    assert_eq!(router.family, Some(0));
    assert_eq!(router.shared, 5);
    let simplify = catalog.entry("simplify").unwrap();
    assert_eq!(simplify.family, None);
    assert_eq!(simplify.shared, 0);
}

#[test]
fn a_catalog_shows_hidden_characters() {
    let mut hidden = skill("a\u{202e}b", 1);
    hidden.description = "x\u{200b}y".to_owned();

    let catalog = Catalog::of(vec![hidden]);

    let entry = &catalog.entries()[0];
    assert_eq!(entry.name, "a\u{202e}b");
    assert!(!entry.shown.contains('\u{202e}'));
    assert!(!entry.about.contains('\u{200b}'));
}

#[test]
fn loading_sends_one_change_numbered_after_the_last() {
    let mut skills = read(&[("simplify", 70)]);

    let first = skills.load("simplify").unwrap();
    assert_eq!(skills.load("simplify"), None);
    let second = skills.unload("simplify").unwrap();

    assert_eq!((first.listed, first.sequence), (true, 1));
    assert_eq!((second.listed, second.sequence), (false, 2));
    assert_eq!(skills.unload("simplify"), None);
    assert_eq!(skills.loaded(), Vec::<String>::new());
}

#[test]
fn listing_again_only_what_is_loaded() {
    let mut skills = read(&[]);
    skills.load("simplify");

    assert_eq!(
        skills.relist("simplify").map(|change| change.sequence),
        Some(2)
    );
    assert_eq!(skills.relist("other"), None);
}

#[test]
fn hears_what_claude_is_told_of_keeping_the_order_of_loading() {
    let mut skills = read(&[]);
    skills.load("b");
    skills.load("a");

    skills.hear(2, &["a".to_owned(), "b".to_owned(), "c".to_owned()]);
    assert_eq!(skills.loaded(), ["b", "a", "c"]);

    skills.hear(2, &["c".to_owned()]);
    assert_eq!(skills.loaded(), ["c"]);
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
