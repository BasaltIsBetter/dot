use dot_transcript::Ink;

use super::*;
use crate::fan::float;
use crate::skills::stock::Catalog;
use crate::skills::stock::tests::skill;

#[test]
fn trims_spans_to_the_room_with_an_ellipsis() {
    let mut spans = vec![
        dot_transcript::Span::new("abc", Ink::Faint),
        dot_transcript::Span::new("defg", Ink::Full),
    ];
    trim_to(&mut spans, 5);
    assert_eq!(
        spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<String>(),
        "abcd…"
    );

    let mut fits = vec![dot_transcript::Span::new("ab", Ink::Full)];
    trim_to(&mut fits, 2);
    assert_eq!(fits[0].text, "ab");
}

#[test]
fn marks_the_hits_found_in_the_name_of_its_own() {
    let catalog = Catalog::of(vec![skill("rust-router", 1), skill("rust-learner", 1)]);
    let entry = catalog.entry("rust-router").unwrap();
    let inks = |hits: &[usize]| {
        marked(entry, hits, Ink::Faint)
            .into_iter()
            .map(|span| (span.text, span.ink))
            .collect::<Vec<_>>()
    };

    assert_eq!(
        inks(&[5, 7]),
        [
            ("r".to_owned(), Ink::Live),
            ("o".to_owned(), Ink::Faint),
            ("u".to_owned(), Ink::Live),
            ("ter".to_owned(), Ink::Faint)
        ]
    );
    assert_eq!(inks(&[0, 1, 2, 3]), [("router".to_owned(), Ink::Faint)]);
}

#[test]
fn a_favourite_wears_a_gold_star_and_the_others_a_hollow_one_brighter_when_chosen() {
    assert_eq!(
        star_look(true, false),
        (Icon::Star, Ink::Rgb(FAVORITES_COLOR))
    );
    assert_eq!(
        star_look(true, true),
        (Icon::Star, Ink::Rgb(FAVORITES_COLOR))
    );
    assert_eq!(star_look(false, true), (Icon::HollowStar, Ink::Full));
    assert_eq!(star_look(false, false), (Icon::HollowStar, Ink::Receding));
}

#[test]
fn the_name_starts_after_the_square_and_stops_before_its_cost_and_the_star() {
    use crate::skills::board::tests::layout;
    use crate::skills::stock::tests::read;
    use crate::skills::view::tests::{drawn, facts, open};

    let long = "a".repeat(200);
    let skills = read(&[(long.as_str(), 1)]);
    let facts = facts(&skills);
    let page = open();
    let layout = layout();
    let board = page.board(&layout, &facts);
    let [left, right] = board.frame.list;
    let regular = layout.advance_of(TextSize::Regular);

    let scene = drawn(&page, &facts, None);

    let line_of = |wanted: &dyn Fn(&str) -> bool| {
        scene
            .panes
            .iter()
            .find_map(|pane| {
                let placed = pane.lines.first()?;
                let text: String = placed
                    .line
                    .spans
                    .iter()
                    .map(|span| span.text.as_str())
                    .collect();
                wanted(&text).then_some((pane.left, placed.top, pane.size, text))
            })
            .unwrap()
    };
    let (name_left, name_top, _, name) = line_of(&|text| text.ends_with('…'));
    let (cost_left, _, cost_size, cost) = line_of(&|text| text == "  1");
    let name_right = name_left + float(name.chars().count()) * regular;
    let cost_right = cost_left + float(cost.chars().count()) * layout.advance_of(cost_size);

    let expected_left = left + SQUARE + TEXT_GAP + DOT + DOT_GAP;
    assert!((name_left - expected_left.round()).abs() <= 1.0);
    assert!((cost_left - name_right.round()).abs() <= 1.0);
    assert!(cost_right <= right - STAR_ZONE + 1.0);
    assert!(cost_right > right - STAR_ZONE - regular - 1.0);

    let middle = name_top + layout.line_height_of(TextSize::Regular) / 2.0;
    let star_left = right - STAR_ZONE;
    let star: Vec<_> = scene
        .marks
        .iter()
        .filter(|mark| mark.left >= star_left && mark.left < right)
        .collect();
    let top = star.iter().map(|mark| mark.top).fold(f32::MAX, f32::min);
    let bottom = star
        .iter()
        .map(|mark| mark.top + mark.height)
        .fold(f32::MIN, f32::max);
    assert!((f32::midpoint(top, bottom) - middle).abs() <= 1.5);
}
