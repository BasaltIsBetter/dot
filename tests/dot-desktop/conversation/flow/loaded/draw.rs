use dot_api::{Detail, ReplyEvent, ToolEnd, ToolKind, ToolUse};

use super::*;
use crate::canvas::Scene;
use crate::conversation::flow::tests::{
    IdTranslator, NARROW, RETINA, after, layout, press_return, scene_at, stage, text_of, type_text,
};

const REPLY: &str = "first line\nsecond line\nthird line";

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

fn pins_of(scene: &Scene) -> Option<&Pane> {
    scene.panes.iter().find(|pane| {
        pane.lines.iter().any(|placed| {
            placed
                .line
                .spans
                .first()
                .is_some_and(|span| span.text == GLYPH)
        })
    })
}

fn waiting(loaded: &[&str]) -> Conversation {
    let mut conversation = Conversation::default();
    conversation.see_loaded(&names(loaded), |_| false);
    conversation
}

fn send(conversation: &mut Conversation, now: Instant) {
    type_text(conversation, "Write the parser", now);
    press_return(conversation, now);
}

fn load_in_the_reply(conversation: &mut Conversation, name: &str, now: Instant) {
    let started = ReplyEvent::ToolStarted {
        id: format!("toolu_{name}"),
        tool: ToolUse {
            kind: ToolKind::Skill,
            subject: name.to_owned(),
        },
    };
    let ended = ReplyEvent::ToolEnded {
        id: format!("toolu_{name}"),
        end: ToolEnd::Done(Detail::Nothing),
    };
    conversation.hear(started, now, &IdTranslator);
    conversation.hear(ended, now, &IdTranslator);
}

fn answered_loading(name: &str, now: Instant) -> Conversation {
    let mut conversation = waiting(&[name]);
    send(&mut conversation, now);
    load_in_the_reply(&mut conversation, name, now);
    conversation.hear(ReplyEvent::Text(REPLY.into()), now, &IdTranslator);
    conversation.end_reply(None, Some(12), now);
    conversation.see_loaded(&names(&[name]), |_| true);
    conversation
}

fn right_edge() -> f32 {
    let stage = stage();
    stage.column[0] - stage.points(LEFT_OF_THE_COLUMN)
}

fn small_advance() -> f32 {
    layout().advance_of(TextSize::Small)
}

#[test]
fn stacks_the_waiting_skills_above_the_reading_line_ending_before_the_column() {
    let start = Instant::now();
    let mut conversation = waiting(&["tdd", "rust-router"]);

    let scene = scene_at(&mut conversation, start);

    let pane = pins_of(&scene).unwrap();
    let texts: Vec<String> = pane.lines.iter().map(text_of).collect();
    assert_eq!(texts, ["◇ tdd", "◇ rust-router"]);
    assert_eq!(pane.size, TextSize::Small);
    let widest = to_f32(rows(columns("◇ rust-router")));
    assert!((pane.left + widest * small_advance() - right_edge()).abs() < 0.01);
    assert_eq!(pane.lines[0].line.indent, 8);
    assert_eq!(pane.lines[1].line.indent, 0);
    let stage = stage();
    let lowest = stage.centre - stage.points(ABOVE_THE_READING_LINE) - stage.row;
    let layout = layout();
    assert_eq!(
        pane.lines[1].top,
        layout.text_top(TextSize::Small, lowest, stage.row)
    );
    assert_eq!(
        pane.lines[0].top,
        layout.text_top(TextSize::Small, lowest - stage.row, stage.row)
    );
    for placed in &pane.lines {
        assert!(
            placed
                .line
                .spans
                .iter()
                .all(|span| span.ink == WAITING_INK && span.heat == 0)
        );
    }
}

#[test]
fn shows_no_skill_in_a_window_without_room_beside_the_column() {
    let start = Instant::now();
    let narrow = Layout::reflowed(NARROW, RETINA);
    let mut conversation = waiting(&["tdd"]);

    conversation.prepare(&narrow, start, true);
    let scene = conversation.scene(&narrow, start, &IdTranslator);

    assert!(pins_of(&scene).is_none());
}

#[test]
fn shows_nothing_when_no_skill_is_loaded() {
    let start = Instant::now();
    let mut conversation = Conversation::default();

    let scene = scene_at(&mut conversation, start);

    assert!(pins_of(&scene).is_none());
}

#[test]
fn cuts_a_long_name_to_the_room_left_of_the_column() {
    let start = Instant::now();
    let long = "a".repeat(400);
    let mut conversation = waiting(&[&long]);

    let scene = scene_at(&mut conversation, start);

    let pane = pins_of(&scene).unwrap();
    let shown = text_of(&pane.lines[0]);
    assert!(shown.ends_with('…'), "{shown}");
    assert!(pane.left >= stage().points(FROM_THE_EDGE) - 0.01);
    assert!(pane.left < stage().points(FROM_THE_EDGE) + small_advance());
}

#[test]
fn glows_live_while_the_reply_loads_the_skill_then_rests() {
    let start = Instant::now();
    let mut conversation = waiting(&["tdd"]);
    send(&mut conversation, start);

    let live = scene_at(&mut conversation, start);
    conversation.end_reply(None, Some(12), after(start, 500));
    let ended = scene_at(&mut conversation, after(start, 600));

    assert_eq!(
        pins_of(&live).unwrap().lines[0].line.spans[0].ink,
        Ink::Live
    );
    let rest = &pins_of(&ended).unwrap().lines[0].line.spans[0];
    assert_eq!((rest.ink, rest.heat), (WAITING_INK, 0));
}

#[test]
fn pins_the_skill_beside_the_answer_that_loaded_it() {
    let start = Instant::now();
    let mut conversation = answered_loading("tdd", start);

    let scene = scene_at(&mut conversation, after(start, 2_000));

    let pane = pins_of(&scene).unwrap();
    assert_eq!(pane.lines.len(), 1);
    let pin = &pane.lines[0];
    assert_eq!(text_of(pin), "◇ tdd");
    assert_eq!(pin.line.spans[1].ink, PINNED_INK);
    let answer = scene.panes[0]
        .lines
        .iter()
        .find(|placed| text_of(placed).contains("first line"))
        .unwrap();
    let layout = layout();
    let middle_of =
        |placed: &Placed, size: TextSize| placed.top + layout.line_height_of(size) / 2.0;
    assert!((middle_of(pin, TextSize::Small) - middle_of(answer, TextSize::Regular)).abs() <= 1.0);
}

#[test]
fn the_glyph_of_a_pinned_skill_cools_from_the_live_colour_in_1_2_seconds() {
    let start = Instant::now();
    let mut conversation = answered_loading("tdd", start);

    let landed = scene_at(&mut conversation, start);
    let cooling = scene_at(&mut conversation, after(start, 600));
    let cooled = scene_at(&mut conversation, after(start, 1_200));

    let glyph = |scene: &Scene| pins_of(scene).unwrap().lines[0].line.spans[0].clone();
    assert_eq!(
        (glyph(&landed).ink, glyph(&landed).heat),
        (Ink::Full, u8::MAX)
    );
    assert!(glyph(&cooling).heat > 0 && glyph(&cooling).heat < u8::MAX);
    assert_eq!(glyph(&cooled).heat, 0);
}

#[test]
fn never_writes_over_the_instrument_nor_out_of_the_window() {
    let stage = stage();
    let shape = |instrument| Shape {
        stage: &stage,
        top_row: 0.0,
        instrument,
    };
    let beside_row = |row| Spot::Beside { row, slot: 0 };
    let top = stage.row_top(10, 0.0);

    assert_eq!(shape(None).top_of(beside_row(10)), Some(top));
    assert_eq!(
        shape(Some([top + stage.row - 1.0, top + 200.0])).top_of(beside_row(10)),
        None
    );
    assert_eq!(
        shape(Some([top - 200.0, top + 1.0])).top_of(beside_row(10)),
        None
    );
    assert_eq!(
        shape(Some([top + stage.row, top + 200.0])).top_of(beside_row(10)),
        Some(top)
    );
    assert_eq!(
        shape(Some([top - 200.0, top])).top_of(beside_row(10)),
        Some(top)
    );
    assert_eq!(shape(None).top_of(beside_row(100_000)), None);
    assert_eq!(
        shape(None).top_of(Spot::Waiting {
            place: 0,
            of: 100_000
        }),
        None
    );
}

#[test]
fn stacks_the_skills_of_one_answer_a_row_apart() {
    let stage = stage();
    let shape = Shape {
        stage: &stage,
        top_row: 0.0,
        instrument: None,
    };

    let first = shape.top_of(Spot::Beside { row: 5, slot: 0 }).unwrap();
    let second = shape.top_of(Spot::Beside { row: 5, slot: 1 }).unwrap();

    assert!((second - first - stage.row).abs() < 0.01);
}
