use winit::keyboard::ModifiersState;

use super::*;
use crate::skills::board::tests::layout;
use crate::skills::board::{Area, Board, Context, STAR_ZONE, Shown};
use crate::skills::stock::Catalog;
use crate::skills::stock::tests::skill;

const CONTEXT: Context = Context {
    used: 147_000,
    base: 21_000,
    window: 1_000_000,
};

fn catalog() -> Catalog {
    Catalog::of(
        (0..30)
            .map(|index| skill(&format!("skill-{index:02}"), 100))
            .collect(),
    )
}

fn board<'a>(catalog: &'a Catalog, loaded: &'a [String], page: &SkillsPage) -> Board<'a> {
    let shown = Shown {
        catalog: Some(catalog),
        loaded,
        favorites: &[],
        context: CONTEXT,
        exchanges: 2,
    };
    Board::of(&layout(), &shown, (page.filter(), page.scroll()))
}

fn key(key: Key, text: Option<&str>) -> Keystroke {
    Keystroke {
        key,
        text: text.map(Into::into),
        modifiers: ModifiersState::empty(),
    }
}

fn typed(text: &str) -> Keystroke {
    key(Key::Character(text.into()), Some(text))
}

fn named(name: NamedKey) -> Keystroke {
    key(Key::Named(name), None)
}

fn middle(area: Area) -> [f32; 2] {
    [area.left + area.width / 2.0, area.top + area.height / 2.0]
}

#[test]
fn escape_closes_and_enter_loads_the_skill_chosen() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);

    assert_eq!(
        page.key(&named(NamedKey::Escape), (&board, &[])),
        Outcome::Close
    );
    assert_eq!(
        page.key(&named(NamedKey::Enter), (&board, &[])),
        Outcome::Load("skill-00".to_owned())
    );
}

#[test]
fn arrows_choose_within_the_list_and_keep_the_choice_in_sight() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);

    page.key(&named(NamedKey::ArrowUp), (&board, &[]));
    assert_eq!(page.index(), 0);
    for _ in 0..40 {
        page.key(&named(NamedKey::ArrowDown), (&board, &[]));
    }
    assert_eq!(page.index(), 29);
    assert_eq!(page.scroll(), 30 - board.rows.len());
    for _ in 0..40 {
        page.key(&named(NamedKey::ArrowUp), (&board, &[]));
    }
    assert_eq!((page.index(), page.scroll()), (0, 0));
}

#[test]
fn typing_searches_and_backspace_takes_a_letter_back() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    page.key(&named(NamedKey::ArrowDown), (&board, &[]));

    page.key(&typed("1"), (&board, &[]));
    page.key(&typed("7"), (&board, &[]));
    assert_eq!(page.filter(), "17");
    assert_eq!(page.index(), 0);

    page.key(&named(NamedKey::Backspace), (&board, &[]));
    assert_eq!(page.filter(), "1");
}

#[test]
fn backspace_without_a_search_unloads_the_last_skill_loaded() {
    let catalog = catalog();
    let loaded = ["skill-03".to_owned(), "skill-07".to_owned()];
    let mut page = SkillsPage::default();
    let board = board(&catalog, &loaded, &page);

    let outcome = page.key(&named(NamedKey::Backspace), (&board, &loaded));

    assert_eq!(outcome, Outcome::Unload("skill-07".to_owned()));
    assert_eq!(
        page.key(&named(NamedKey::Backspace), (&board, &[])),
        Outcome::Nothing
    );
}

#[test]
fn a_star_marks_the_skill_chosen_and_is_not_searched() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);

    assert_eq!(
        page.key(&typed("*"), (&board, &[])),
        Outcome::Star("skill-00".to_owned())
    );
    assert_eq!(page.filter(), "");
}

#[test]
fn command_f_marks_the_skill_chosen_and_is_not_searched() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    page.key(&named(NamedKey::ArrowDown), (&board, &[]));
    let mut command_f = typed("f");
    command_f.modifiers = ModifiersState::SUPER;

    assert_eq!(
        page.key(&command_f, (&board, &[])),
        Outcome::Star("skill-01".to_owned())
    );
    assert_eq!(page.filter(), "");
    assert_eq!(page.index(), 1);
}

#[test]
fn command_f_with_nothing_listed_does_nothing_and_f_alone_searches() {
    let empty = Catalog::of(Vec::new());
    let mut page = SkillsPage::default();
    let board = board(&empty, &[], &page);
    let mut command_f = typed("f");
    command_f.modifiers = ModifiersState::SUPER;

    assert_eq!(page.key(&command_f, (&board, &[])), Outcome::Nothing);
    assert_eq!(page.key(&typed("f"), (&board, &[])), Outcome::Nothing);
    assert_eq!(page.filter(), "f");
}

#[test]
fn shortcuts_and_control_characters_are_not_searched() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    let mut command = typed("a");
    command.modifiers = ModifiersState::SUPER;
    let mut control = typed("a");
    control.modifiers = ModifiersState::CONTROL;

    for stroke in [command, control, typed("\u{7f}"), named(NamedKey::Tab)] {
        assert_eq!(page.key(&stroke, (&board, &[])), Outcome::Nothing);
    }
    assert_eq!(page.filter(), "");
}

#[test]
fn a_click_on_a_row_chooses_it_and_loads_it_on_release() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    let row = board.rows[2];
    let at = [board.frame.list[0] + 5.0, row.top + 5.0];

    assert_eq!(page.press(at, false, (&board, &[])), Outcome::Nothing);
    assert_eq!(page.index(), 2);
    assert_eq!(
        page.release(at, (&board, false)),
        Outcome::Load("skill-02".to_owned())
    );
    assert!(page.drag().is_none());
}

#[test]
fn a_row_dropped_outside_the_map_loads_nothing_and_inside_loads_it() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    let row = board.rows[0];
    let from = [board.frame.list[0] + 5.0, row.top + 5.0];
    let away = [from[0] + 40.0, from[1]];

    page.press(from, false, (&board, &[]));
    page.move_to(away, &board);
    assert!(page.drag().is_some_and(|drag| drag.moved));
    assert_eq!(page.release(away, (&board, false)), Outcome::Nothing);

    page.press(from, false, (&board, &[]));
    let inside = middle(board.frame.map);
    page.move_to(inside, &board);
    assert_eq!(
        page.release(inside, (&board, false)),
        Outcome::Load("skill-00".to_owned())
    );
}

#[test]
fn a_small_move_is_still_a_click() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    let row = board.rows[0];
    let from = [board.frame.list[0] + 5.0, row.top + 5.0];

    page.press(from, false, (&board, &[]));
    page.move_to([from[0] + 4.0, from[1] + 4.0], &board);

    assert!(page.drag().is_some_and(|drag| !drag.moved));
}

#[test]
fn shift_and_a_click_mark_a_favourite() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    let row = board.rows[1];

    let outcome = page.press(
        [board.frame.list[0] + 5.0, row.top + 5.0],
        true,
        (&board, &[]),
    );

    assert_eq!(outcome, Outcome::Star("skill-01".to_owned()));
    assert!(page.drag().is_none());
}

#[test]
fn a_click_on_the_star_marks_a_favourite_and_a_click_beside_it_does_not() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    let row = board.rows[2];
    let right = board.frame.list[1];
    let star = [right - 2.0, row.top + row.height / 2.0];
    let beside = [right - STAR_ZONE - 1.0, star[1]];

    assert_eq!(
        page.press(star, false, (&board, &[])),
        Outcome::Star("skill-02".to_owned())
    );
    assert!(page.drag().is_none());
    assert_eq!(page.index(), 2);

    assert_eq!(page.press(beside, false, (&board, &[])), Outcome::Nothing);
    assert!(page.drag().is_some());
}

#[test]
fn a_loaded_skill_unloads_on_a_click_or_out_of_the_map() {
    let catalog = catalog();
    let loaded = ["skill-05".to_owned()];
    let mut page = SkillsPage::default();
    let board = board(&catalog, &loaded, &page);
    let tile = board
        .blocks
        .iter()
        .find(|block| block.part == Part::Skill(0))
        .unwrap()
        .area;

    page.press(middle(tile), false, (&board, &loaded));
    assert_eq!(
        page.release(middle(tile), (&board, false)),
        Outcome::Unload("skill-05".to_owned())
    );

    page.press(middle(tile), false, (&board, &loaded));
    let inside = [tile.left + 1.0, board.frame.whole.bottom() - 1.0];
    page.move_to(inside, &board);
    assert_eq!(page.release(inside, (&board, false)), Outcome::Nothing);

    page.press(middle(tile), false, (&board, &loaded));
    let out = [board.frame.list[0], tile.top];
    page.move_to(out, &board);
    assert_eq!(
        page.release(out, (&board, false)),
        Outcome::Unload("skill-05".to_owned())
    );
}

#[test]
fn the_conversation_goes_to_its_last_exchange_or_is_forgotten_out_of_the_map() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    let talk = board
        .blocks
        .iter()
        .find(|block| block.part == Part::Conversation)
        .unwrap()
        .area;
    let out = [board.frame.list[0], talk.top];

    page.press(middle(talk), false, (&board, &[]));
    assert_eq!(
        page.release(middle(talk), (&board, false)),
        Outcome::LastExchange
    );

    page.press(middle(talk), false, (&board, &[]));
    page.move_to(out, &board);
    assert_eq!(page.release(out, (&board, false)), Outcome::Forget);

    page.press(middle(talk), false, (&board, &[]));
    page.move_to(out, &board);
    assert_eq!(page.release(out, (&board, true)), Outcome::Nothing);

    page.press(middle(talk), false, (&board, &[]));
    page.move_to([talk.left + 1.0, talk.top + 1.0], &board);
    assert_eq!(
        page.release([talk.left + 1.0, talk.top + 1.0], (&board, false)),
        Outcome::Nothing
    );
}

#[test]
fn the_system_and_empty_places_hold_nothing() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    let system = board
        .blocks
        .iter()
        .find(|block| block.part == Part::System)
        .unwrap()
        .area;

    assert_eq!(
        page.press(middle(system), false, (&board, &[])),
        Outcome::Nothing
    );
    assert!(page.drag().is_none());
    assert_eq!(
        page.press([1.0, 1.0], false, (&board, &[])),
        Outcome::Nothing
    );
    assert_eq!(page.release([1.0, 1.0], (&board, false)), Outcome::Nothing);
}

#[test]
fn a_tile_beyond_the_loaded_skills_holds_nothing() {
    let catalog = catalog();
    let loaded = ["skill-05".to_owned()];
    let mut page = SkillsPage::default();
    let board = board(&catalog, &loaded, &page);
    let tile = board
        .blocks
        .iter()
        .find(|block| block.part == Part::Skill(0))
        .unwrap()
        .area;

    assert_eq!(
        page.press(middle(tile), false, (&board, &[])),
        Outcome::Nothing
    );
    assert!(page.drag().is_none());
}

#[test]
fn hovering_a_row_chooses_it() {
    let catalog = catalog();
    let mut page = SkillsPage::default();
    let board = board(&catalog, &[], &page);
    let row = board.rows[3];

    page.move_to([board.frame.list[0] + 5.0, row.top + 5.0], &board);
    assert_eq!(page.index(), 3);
    page.move_to([1.0, 1.0], &board);
    assert_eq!(page.index(), 3);
}

#[test]
fn the_wheel_scrolls_a_row_per_forty_pixels_within_the_list() {
    let mut page = SkillsPage::default();

    page.wheel(39.0, 30);
    assert_eq!(page.scroll(), 0);
    page.wheel(1.0, 30);
    assert_eq!(page.scroll(), 1);
    page.wheel(4_000.0, 30);
    assert_eq!(page.scroll(), 29);
    page.wheel(-80.0, 30);
    assert_eq!(page.scroll(), 27);
    page.wheel(-4_000.0, 30);
    assert_eq!(page.scroll(), 0);
}

#[test]
fn settling_keeps_the_choice_and_the_scroll_within_the_list() {
    let mut page = SkillsPage {
        index: 29,
        scroll: 29,
        ..SkillsPage::default()
    };
    let few = Catalog::of(vec![skill("a", 1), skill("b", 1)]);
    let board = board(&few, &[], &page);

    page.settle(&board);

    assert_eq!((page.index(), page.scroll()), (1, 1));
}
