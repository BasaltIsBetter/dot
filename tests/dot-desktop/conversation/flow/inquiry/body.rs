use std::time::Instant;

use dot_api::{Question, Questions};

use super::*;
use crate::conversation::flow::inquiry::rows::tests::text_of;
use crate::conversation::flow::inquiry::tests::{WIDTH, choice, later};
use crate::conversation::flow::tests::IdTranslator;
use winit::keyboard::{Key, ModifiersState, NamedKey};

fn put(asked: Vec<Question>) -> Inquiry {
    let questions = Questions {
        tool_id: "t".to_owned(),
        asked,
    };
    Inquiry::new(&questions, WIDTH, Instant::now(), &IdTranslator).unwrap()
}

fn rows(inquiry: &Inquiry) -> Vec<String> {
    inquiry
        .laid
        .rows
        .iter()
        .map(|row| text_of(&row.line))
        .collect()
}

fn line_with<'i>(inquiry: &'i Inquiry, text: &str) -> &'i Line {
    &inquiry
        .laid
        .rows
        .iter()
        .find(|row| text_of(&row.line).contains(text))
        .unwrap_or_else(|| panic!("no row with {text}: {:#?}", rows(inquiry)))
        .line
}

fn library() -> Question {
    let mut chrono = choice("chrono (Recommended)");
    chrono.hint = "the usual one".to_owned();
    let mut jiff = choice("jiff");
    jiff.hint = "newer".to_owned();
    jiff.preview = "┌─ src ─┐\n│ use jiff;\n└───────┘".to_owned();
    Question {
        header: "Library".to_owned(),
        text: "Which library should we use?".to_owned(),
        details: "Both handle time zones.".to_owned(),
        choices: vec![chrono, jiff],
        several: false,
    }
}

#[test]
fn titles_the_question_with_its_number_header_and_kind() {
    let inquiry = put(vec![library()]);

    let title = line_with(&inquiry, "Which library");

    assert_eq!(
        text_of(title),
        "  1. Library  Which library should we use?  · question-one-choice"
    );
    assert_eq!(title.spans[0].ink, FRAME_INK);
    assert_eq!(
        (title.spans[1].text.as_str(), title.spans[1].heat),
        ("Library", HOT)
    );
    assert_eq!(title.spans[2].ink, Ink::Full);
    assert_eq!(title.spans[3].ink, FRAME_INK);
    let details = line_with(&inquiry, "Both handle");
    assert_eq!(details.indent, TEXT_INDENT + DETAILS_INDENT);
    assert_eq!(details.spans[0].ink, Ink::Secondary);
}

#[test]
fn shows_each_choice_with_its_mark_key_tag_and_hint() {
    let inquiry = put(vec![library()]);

    let chrono = line_with(&inquiry, "chrono");
    let jiff = line_with(&inquiry, "jiff");

    assert_eq!(
        text_of(chrono),
        "  ▸ ○ a  chrono  question-recommended  the usual one"
    );
    assert!(chrono.spans[3].style.underlined);
    assert_eq!(chrono.spans[4].heat, RECOMMENDED_HEAT);
    assert_eq!(chrono.spans[5].ink, FRAME_INK);
    assert_eq!(text_of(jiff), "    ○ b  jiff  newer");
    assert_eq!(jiff.spans[3].ink, Ink::Secondary);
    assert!(!jiff.spans[3].style.underlined);
    assert_eq!(
        inquiry.focus_row(),
        inquiry
            .laid
            .rows
            .iter()
            .position(|row| row.line == *chrono)
            .unwrap()
    );
}

#[test]
fn marks_the_choices_picked_and_squares_several_choices() {
    let mut checks = library();
    checks.several = true;
    let mut inquiry = put(vec![checks]);
    inquiry.key(
        &Key::Character("b".into()),
        Some("b"),
        ModifiersState::empty(),
        later(Instant::now()),
    );

    let jiff = line_with(&inquiry, "jiff");
    let chrono = line_with(&inquiry, "chrono");

    assert_eq!(jiff.spans[1].text, "■");
    assert_eq!(jiff.spans[1].heat, HOT);
    assert_eq!(chrono.spans[1].text, "□");
    assert_eq!(jiff.spans[3].ink, Ink::Full);
    assert!(text_of(line_with(&inquiry, "question-several-choices")).contains("Library"));
}

#[test]
fn puts_a_long_hint_under_its_label() {
    let mut long = choice("short");
    long.hint = "word ".repeat(30);
    let inquiry = put(vec![Question {
        header: "H".to_owned(),
        text: "T?".to_owned(),
        details: String::new(),
        choices: vec![long, choice("other")],
        several: false,
    }]);

    let label = line_with(&inquiry, "short");
    let first_hint = inquiry
        .laid
        .rows
        .iter()
        .map(|row| &row.line)
        .find(|line| text_of(line).trim_start().starts_with("word"))
        .unwrap();

    assert_eq!(text_of(label).trim_end(), "  ▸ ○ a  short");
    assert_eq!(first_hint.indent, TEXT_INDENT + LEAD);
    assert_eq!(first_hint.spans[0].ink, FRAME_INK);
}

#[test]
fn offers_the_own_words_then_writes_them_on_their_rows() {
    let mut inquiry = put(vec![library()]);
    assert_eq!(
        text_of(line_with(&inquiry, "question-own-words")),
        "       ✎ question-own-words"
    );
    let at = later(Instant::now());
    for _ in 0..2 {
        inquiry.key(
            &Key::Named(NamedKey::ArrowDown),
            None,
            ModifiersState::empty(),
            at,
        );
    }
    let focused = line_with(&inquiry, "question-own-words");
    assert_eq!(focused.spans[1].ink, Ink::Secondary);
    assert_eq!(inquiry.laid.caret, None);

    inquiry.type_text(&"long words ".repeat(20));

    let first = line_with(&inquiry, "✎");
    assert!(text_of(first).starts_with("  ▸    ✎ long words"));
    assert_eq!(first.spans[2].heat, WRITING_HEAT);
    let caret = inquiry.laid.caret.unwrap();
    assert!(
        caret
            > inquiry
                .laid
                .rows
                .iter()
                .position(|row| row.line == *first)
                .unwrap()
    );
    let last = &inquiry.laid.rows[caret].line;
    assert_eq!(last.indent, TEXT_INDENT + 7);
}

#[test]
fn ends_several_choices_with_a_next_button_that_waits_for_a_choice() {
    let mut first = library();
    first.several = true;
    let mut inquiry = put(vec![first, library()]);

    let waiting = line_with(&inquiry, "question-next");
    assert_eq!(waiting.spans[1].ink, FRAME_INK);
    assert_eq!(waiting.spans[2].text, "  question-pick-one");

    inquiry.key(
        &Key::Character("a".into()),
        Some("a"),
        ModifiersState::empty(),
        later(Instant::now()),
    );
    let ready = line_with(&inquiry, "question-next");
    assert_eq!(ready.spans[1].heat, NEXT_HEAT);
    assert_eq!(ready.spans.len(), 2);
    let blank_before = inquiry
        .laid
        .rows
        .iter()
        .position(|row| row.line == *ready)
        .unwrap()
        - 1;
    assert_eq!(inquiry.laid.rows[blank_before].line.spans, Vec::new());
}

#[test]
fn the_last_question_s_button_sends() {
    let mut only = library();
    only.several = true;

    let inquiry = put(vec![only]);

    assert!(text_of(line_with(&inquiry, "question-send")).contains("question-send"));
}

#[test]
fn shows_the_preview_of_the_choice_in_focus_with_its_frame_ruled() {
    let mut inquiry = put(vec![library()]);
    assert!(text_of(line_with(&inquiry, "question-previews")).contains("question-previews"));

    inquiry.key(
        &Key::Named(NamedKey::ArrowDown),
        None,
        ModifiersState::empty(),
        later(Instant::now()),
    );

    assert_eq!(
        text_of(line_with(&inquiry, "question-preview ·")).trim(),
        "question-preview · jiff"
    );
    let frame = line_with(&inquiry, "┌─ src ─┐");
    assert!(frame.spans[0].style.ruled);
    let code = line_with(&inquiry, "use jiff;");
    assert!(code.spans[0].style.ruled);
    assert_eq!(code.spans[1].ink, Ink::Secondary);
    assert!(!code.spans[1].style.ruled);
}

#[test]
fn splits_a_title_at_the_header_and_the_kind_whatever_the_rows() {
    let whole = "Head  some text  · kind";

    let spans = split(whole, 0..whole.len(), [4, 15]);

    let texts: Vec<&str> = spans.iter().map(|span| span.text.as_str()).collect();
    assert_eq!(texts, ["Head", "  some text", "  · kind"]);
    let tail = split(whole, 11..whole.len(), [4, 15]);
    assert_eq!(tail[0].text, "text");
    assert_eq!(tail[1].ink, FRAME_INK);
}
