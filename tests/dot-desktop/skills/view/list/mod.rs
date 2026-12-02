use dot_transcript::Ink;

use super::row::{HOLLOW_STAR, STAR};
use super::section::SELECTED_FILL;
use crate::skills::Drag;
use crate::skills::stock::FAVORITES_COLOR;
use crate::skills::stock::SessionSkills;
use crate::skills::stock::tests::read;
use crate::skills::view::pen::tinted;
use crate::skills::view::tests::{drawn, facts, open, texts};

#[test]
fn while_reading_the_list_says_so_and_lists_nothing() {
    let reading = SessionSkills::new(None);

    let scene = drawn(&open(), &facts(&reading), None);

    let texts = texts(&scene);
    assert!(texts.contains(&"skills-reading".to_owned()));
    assert!(
        !texts
            .iter()
            .any(|text| text.contains("skills-drag-into-map"))
    );
}

#[test]
fn heads_the_list_with_what_to_do_then_sections_and_rows() {
    let skills = read(&[
        ("rust-router", 300),
        ("rust-learner", 100),
        ("simplify", 70),
    ]);

    let texts = texts(&drawn(&open(), &facts(&skills), None));

    assert!(texts.contains(&"skills-drag-into-map".to_owned()));
    assert!(texts.contains(&"RUST".to_owned()));
    assert!(texts.contains(&"skills-others".to_uppercase()));
    assert!(texts.iter().any(|text| text == "rust-learner"));
    assert!(texts.contains(&"  300".to_owned()));
}

#[test]
fn the_skill_chosen_shows_its_family_and_what_it_is_for() {
    let skills = read(&[("rust-router", 300), ("rust-learner", 100)]);

    let texts = texts(&drawn(&open(), &facts(&skills), None));

    assert!(texts.contains(&"rust · What rust-learner does.".to_owned()));
    assert!(
        !texts
            .iter()
            .any(|text| text.contains("What rust-router does."))
    );
}

#[test]
fn a_search_marks_the_letters_found_and_counts_what_matches() {
    let skills = read(&[("rust-router", 300), ("simplify", 70)]);
    let mut page = open();
    page.filter.push_str("rou");

    let scene = drawn(&page, &facts(&skills), None);

    let texts = texts(&scene);
    assert!(texts.contains(&"⌕  rou   1 / 2".to_owned()));
    let marked = scene
        .panes
        .iter()
        .flat_map(|pane| &pane.lines)
        .flat_map(|placed| &placed.line.spans)
        .find(|span| span.ink == Ink::Live && span.text == "rou");
    assert!(marked.is_some());
}

#[test]
fn a_search_that_finds_nothing_says_so() {
    let skills = read(&[("simplify", 70)]);
    let mut page = open();
    page.filter.push_str("zz");

    assert!(texts(&drawn(&page, &facts(&skills), None)).contains(&"skills-no-match".to_owned()));
}

#[test]
fn a_favourite_wears_a_gold_star_and_the_chosen_row_a_hollow_one() {
    let skills = read(&[("a", 1), ("b", 1), ("c", 1)]);
    let favorites = ["c".to_owned()];
    let mut facts = facts(&skills);
    facts.favorites = &favorites;

    let scene = drawn(&open(), &facts, None);

    let stars: Vec<(String, Ink)> = scene
        .panes
        .iter()
        .flat_map(|pane| &pane.lines)
        .flat_map(|placed| &placed.line.spans)
        .filter(|span| span.text.starts_with('★') || span.text.starts_with('☆'))
        .map(|span| (span.text.clone(), span.ink))
        .collect();
    assert!(stars.contains(&(STAR.to_owned(), Ink::Rgb(FAVORITES_COLOR))));
    assert_eq!(stars.iter().filter(|(text, _)| text == STAR).count(), 2);
    assert!(stars.iter().all(|(text, _)| text != HOLLOW_STAR));
}

#[test]
fn the_rows_below_and_above_are_counted() {
    let many: Vec<(String, u64)> = (0..40).map(|index| (format!("s-{index:02}"), 10)).collect();
    let names: Vec<(&str, u64)> = many
        .iter()
        .map(|(name, tokens)| (name.as_str(), *tokens))
        .collect();
    let skills = read(&names);
    let mut page = open();
    page.scroll = 3;

    let texts = texts(&drawn(&page, &facts(&skills), None));

    assert!(texts.iter().any(|text| text.ends_with("skills-more-below")));
    assert!(texts.contains(&"3 skills-more-above".to_owned()));
}

#[test]
fn a_dragged_skill_follows_the_pointer_as_a_square() {
    let skills = read(&[("simplify", 70)]);
    let mut page = open();
    page.drag = Some(Drag {
        held: crate::skills::Held::Candidate("simplify".to_owned()),
        from: [0.0, 0.0],
        moved: true,
    });

    let scene = drawn(&page, &facts(&skills), Some([500.0, 400.0]));

    let square = scene.grounds.iter().any(|ground| {
        (ground.left..=ground.left + ground.width).contains(&500.0)
            && (ground.top..=ground.top + ground.height).contains(&400.0)
            && ground.color == tinted(crate::skills::stock::OTHERS_COLOR, SELECTED_FILL)
    });
    assert!(square);
}
