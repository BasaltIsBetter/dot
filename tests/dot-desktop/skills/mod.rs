use super::*;
use crate::skills::board::tests::layout;
use crate::skills::board::{Board, Shown};
use crate::skills::stock::Catalog;
use crate::skills::stock::tests::skill;

#[test]
fn opens_with_a_fade_of_120_ms_and_closes_at_once() {
    let now = Instant::now();
    let mut page = SkillsPage::default();
    assert!(!page.is_open());
    assert!(page.shown(now).abs() < f64::EPSILON);

    page.open(now);
    assert!(page.is_open());
    assert!(page.shown(now) < 0.01);
    assert!(page.is_moving(now + Duration::from_millis(60)));
    assert!((page.shown(now + Duration::from_millis(120)) - 1.0).abs() < f64::EPSILON);
    assert!(!page.is_moving(now + Duration::from_millis(120)));

    page.close();
    assert!(!page.is_open());
    assert!(page.shown(now).abs() < f64::EPSILON);
}

#[test]
fn opening_again_starts_afresh() {
    let now = Instant::now();
    let mut page = SkillsPage::default();
    page.open(now);
    page.filter.push_str("rust");
    page.index = 4;

    page.open(now);

    assert_eq!(page.filter(), "");
    assert_eq!(page.index(), 0);
}

#[test]
fn a_skill_just_loaded_glows_then_cools_in_450_ms() {
    let now = Instant::now();
    let mut page = SkillsPage::default();

    page.flash("simplify", now);

    assert!((page.flash_of("simplify", now) - 1.0).abs() < f64::EPSILON);
    let halfway = page.flash_of("simplify", now + Duration::from_millis(225));
    assert!((halfway - 0.125).abs() < 0.001);
    assert!(page.flash_of("simplify", now + COOLING).abs() < f64::EPSILON);
    assert!(page.flash_of("other", now).abs() < f64::EPSILON);
    assert!(page.is_moving(now + Duration::from_millis(449)));
    assert!(!page.is_moving(now + COOLING));
}

#[test]
fn a_star_glows_on_its_own_and_warms_again_when_touched() {
    let now = Instant::now();
    let mut page = SkillsPage::default();

    page.star("a", now);
    page.star("a", now + Duration::from_millis(300));

    assert!((page.star_of("a", now + Duration::from_millis(300)) - 1.0).abs() < f64::EPSILON);
    assert!(page.flash_of("a", now).abs() < f64::EPSILON);
    assert_eq!(page.starred.len(), 1);
}

#[test]
fn cooled_traces_are_forgotten_when_a_new_one_comes() {
    let now = Instant::now();
    let mut page = SkillsPage::default();
    page.flash("old", now);

    page.flash("new", now + Duration::from_secs(1));

    assert_eq!(page.flashes.len(), 1);
}

#[test]
fn follows_a_skill_to_its_new_place_in_the_list() {
    let catalog = Catalog::of(
        (0..30)
            .map(|index| skill(&format!("s-{index:02}"), 10))
            .collect(),
    );
    let shown = Shown {
        catalog: Some(&catalog),
        loaded: &[],
        favorites: &[],
        context: Context::default(),
        exchanges: 0,
    };
    let mut page = SkillsPage::default();
    let board = Board::of(&layout(), &shown, ("", 0));

    page.follow("s-28", &board);
    assert_eq!(page.index(), 28);
    assert_eq!(page.scroll(), 29 - board.rows.len());
    page.follow("s-01", &board);
    assert_eq!((page.index(), page.scroll()), (1, 1));
    page.follow("missing", &board);
    assert_eq!(page.index(), 1);
}
