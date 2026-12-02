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
