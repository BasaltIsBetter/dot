use super::*;
use crate::skills::board::tests::layout;
use crate::skills::board::{Context, Shown};
use crate::skills::stock::tests::read;
use crate::skills::view::tests::{Words, facts};

fn texts(pen: &Pen<'_>) -> Vec<String> {
    pen.panes
        .iter()
        .flat_map(|pane| &pane.lines)
        .map(|placed| {
            placed
                .line
                .spans
                .iter()
                .map(|span| span.text.as_str())
                .collect()
        })
        .collect()
}

#[test]
fn the_legend_names_the_favourites_and_the_coloured_families_within_the_map() {
    let names: Vec<String> = (0..40)
        .flat_map(|family| [format!("s{family}x-a"), format!("s{family}x-b")])
        .collect();
    let pairs: Vec<(&str, u64)> = names.iter().map(|name| (name.as_str(), 1)).collect();
    let skills = read(&pairs);
    let layout = layout();
    let facts = facts(&skills);
    let shown = Shown {
        catalog: skills.catalog(),
        loaded: &[],
        favorites: &[],
        context: Context::default(),
        exchanges: 0,
    };
    let board = Board::of(&layout, &shown, ("", 0));
    let mut pen = Pen::new(&layout, 1.0);

    draw_legend(&mut pen, &board, &facts, &Words);

    assert_eq!(texts(&pen).len(), 6);
    assert!(
        pen.marks
            .iter()
            .all(|mark| mark.left + mark.width <= board.frame.whole.right())
    );
}

#[test]
fn only_a_loaded_skill_or_the_conversation_wears_a_tag() {
    let layout = layout();
    let mut pen = Pen::new(&layout, 1.0);

    draw_tag(
        &mut pen,
        &Held::Candidate("a".to_owned()),
        [10.0, 10.0],
        &Words,
    );
    assert_eq!(pen.panes.len(), 0);
    draw_tag(&mut pen, &Held::Conversation, [10.0, 10.0], &Words);
    draw_tag(
        &mut pen,
        &Held::Loaded("simplify".to_owned()),
        [10.0, 10.0],
        &Words,
    );

    assert_eq!(texts(&pen), ["skills-conversation", "simplify"]);
}

#[test]
fn the_gauge_is_empty_without_a_context_window() {
    let skills = read(&[]);
    let layout = layout();
    let mut facts = facts(&skills);
    facts.context.window = 0;
    let shown = Shown {
        catalog: skills.catalog(),
        loaded: &[],
        favorites: &[],
        context: facts.context,
        exchanges: 0,
    };
    let board = Board::of(&layout, &shown, ("", 0));
    let mut pen = Pen::new(&layout, 1.0);

    draw_gauge(&mut pen, &board, &facts);

    let filled = pen.marks.last().unwrap();
    assert!(filled.height.abs() < f32::EPSILON);
}
