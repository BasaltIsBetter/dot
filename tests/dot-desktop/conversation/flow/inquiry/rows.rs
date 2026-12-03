use std::time::Duration;

use dot_api::Questions;

use super::*;
use crate::conversation::flow::inquiry::tests::{WIDTH, inquiry, later, question};
use crate::conversation::flow::tests::IdTranslator;
use dot_transcript::{TextWidth, columns};
use winit::keyboard::{Key, ModifiersState, NamedKey};

const TOP: f32 = 100.0;
const ROW: f32 = 20.0;
const RISE: f32 = 8.0;

pub(in crate::conversation::flow::inquiry) fn text_of(line: &Line) -> String {
    let spans: String = line.spans.iter().map(|span| span.text.as_str()).collect();
    format!("{}{spans}", " ".repeat(usize::from(line.indent)))
}

fn texts(inquiry: &Inquiry) -> Vec<String> {
    inquiry
        .laid
        .rows
        .iter()
        .map(|row| text_of(&row.line))
        .collect()
}

fn row_top(row: usize) -> f32 {
    TOP + ROW * f32::from(u16::try_from(row).unwrap())
}

fn placed(inquiry: &Inquiry, now: Instant, caret: bool) -> Vec<Placed> {
    inquiry.lines(row_top, (ROW, 10_000.0, RISE), (now, caret))
}

#[test]
fn frames_the_questions_from_edge_to_edge_of_the_column() {
    let inquiry = inquiry(Instant::now());
    let texts = texts(&inquiry);
    let full = WIDTH.columns() + 2;

    let head = &texts[0];
    assert!(head.starts_with("╭─ ? questions-asked ─"), "{head}");
    assert!(head.ends_with("─ 1 / 2 ─╮"), "{head}");
    assert_eq!(columns(head), full);
    let foot = texts.last().unwrap();
    assert!(foot.starts_with("╰─ question-keys-pick  ─"), "{foot}");
    assert!(foot.ends_with("─╯"));
    assert_eq!(columns(foot), full);
    assert!(
        inquiry.laid.rows[1..texts.len() - 1]
            .iter()
            .all(|row| row.boxed)
    );
    assert!(!inquiry.laid.rows[0].boxed);
    let ruled = inquiry.laid.rows[0].line.spans[0].style.ruled;
    assert!(ruled);
}

#[test]
fn shows_tabs_and_stacks_the_answers_above_the_box() {
    let now = Instant::now();
    let mut inquiry = inquiry(now);
    assert_eq!(texts(&inquiry)[1].trim(), "● Scope   ○ Checks");

    inquiry.press(
        inquiry
            .laid
            .rows
            .iter()
            .position(|row| row.target == Some(Target::Option(1)))
            .unwrap(),
        later(now),
    );

    let texts = texts(&inquiry);
    assert_eq!(texts[0], "✓ Scope  tests");
    assert_eq!(inquiry.laid.rows[0].target, Some(Target::Question(0)));
    assert_eq!(texts[1], "");
    assert!(texts[2].starts_with("╭─"));
    assert_eq!(texts[3].trim(), "✓ Scope   ● Checks");
    assert!(texts.last().unwrap().starts_with("╰─ question-keys-check"));
}

#[test]
fn names_what_is_missing_once_the_user_sends_too_early() {
    let now = Instant::now();
    let mut inquiry = inquiry(now);

    inquiry.key(
        &Key::Named(NamedKey::Enter),
        None,
        ModifiersState::SUPER,
        later(now),
    );

    let foot = inquiry.laid.rows.last().unwrap();
    let label = &foot.line.spans[1];
    assert_eq!(label.text, "questions-missing Scope, Checks ");
    assert_eq!(label.heat, HOT);
}

#[test]
fn says_the_answers_with_the_labels_and_the_own_words_quoted() {
    let words = Words::new(1, &IdTranslator);
    let mut asked = Asked::of(&question("Checks", &["fmt", "clippy"], true));
    asked.pick(1);
    asked.pick(0);
    asked.write("doc");

    assert_eq!(
        words.answer_of(&asked),
        "fmt, clippy, quote-opendocquote-close"
    );
}

#[test]
fn draws_the_sides_of_the_box_on_its_rows_and_lets_the_question_rise_into_place() {
    let now = Instant::now();
    let inquiry = inquiry(now);
    let title = inquiry
        .laid
        .rows
        .iter()
        .position(|row| row.arriving)
        .unwrap();
    let title_of = |lines: &[Placed]| {
        lines
            .iter()
            .find(|placed| text_of(&placed.line).contains("Scope?"))
            .map(|placed| (placed.top, placed.line.alpha))
            .unwrap()
    };

    let arriving = placed(&inquiry, now, false);
    let halfway = placed(&inquiry, now + Duration::from_millis(100), false);
    let settled = placed(&inquiry, now + Duration::from_millis(300), false);

    let sides = settled
        .iter()
        .filter(|placed| text_of(&placed.line).trim() == "│")
        .count();
    let boxed = inquiry.laid.rows.iter().filter(|row| row.boxed).count();
    assert_eq!(sides, 2 * boxed);
    let right = u16::try_from(WIDTH.columns() + 1).unwrap();
    assert!(settled.iter().any(|placed| placed.line.indent == right));
    assert_eq!(title_of(&arriving), (row_top(title) + RISE, 0));
    let (top, alpha) = title_of(&halfway);
    assert!(top > row_top(title) && top < row_top(title) + RISE);
    assert!(alpha > 0 && alpha < 255);
    assert_eq!(title_of(&settled), (row_top(title), 255));
    assert!(inquiry.is_arriving(now + Duration::from_millis(299)));
    assert!(!inquiry.is_arriving(now + Duration::from_millis(300)));
}

#[test]
fn the_question_mark_beats_between_half_and_full_heat() {
    let now = Instant::now();
    let inquiry = inquiry(now);

    let heat_at = |delay: u64| {
        placed(&inquiry, now + Duration::from_millis(delay), false)[0]
            .line
            .spans[1]
            .heat
    };

    let heats: Vec<u8> = (0..14).map(|step| heat_at(step * 100)).collect();
    assert!(heats.iter().all(|&heat| heat >= 127));
    assert!(heats.iter().max() > Some(&250));
    assert!(heats.iter().min() < Some(&140));
}

#[test]
fn writes_the_caret_after_the_own_words_while_it_is_lit() {
    let now = Instant::now();
    let at = later(now);
    let mut inquiry = inquiry(now);
    for _ in 0..2 {
        inquiry.key(
            &Key::Named(NamedKey::ArrowDown),
            None,
            ModifiersState::empty(),
            at,
        );
    }
    inquiry.type_text("mine");
    let row = inquiry.laid.caret.unwrap();
    assert_eq!(inquiry.focus_row(), row);

    let lit = placed(&inquiry, at, true);
    let dark = placed(&inquiry, at, false);

    let mine = |lines: &[Placed]| {
        lines
            .iter()
            .find(|placed| {
                (placed.top - row_top(row)).abs() < 0.5 && text_of(&placed.line).contains("mine")
            })
            .map(|placed| text_of(&placed.line))
            .unwrap()
    };
    assert!(mine(&lit).ends_with("mine_"));
    assert!(mine(&dark).ends_with("mine"));
    let (caret_row, column) = inquiry.caret_cell().unwrap();
    assert_eq!(caret_row, row);
    assert_eq!(column, columns(&mine(&dark)));
}

#[test]
fn fits_a_narrow_column_without_overflowing() {
    let narrow = TextWidth::new(22);
    let questions = Questions {
        tool_id: "t".to_owned(),
        asked: vec![question(
            "A very long header",
            &["a very long label indeed"],
            false,
        )],
    };
    let inquiry = Inquiry::new(&questions, narrow, Instant::now(), &IdTranslator).unwrap();

    let full = narrow.columns() + 2;
    for row in &inquiry.laid.rows {
        let room = if row.boxed { full - 2 } else { full };
        let text = text_of(&row.line);
        assert!(columns(&text) <= room, "{text}");
    }
}
