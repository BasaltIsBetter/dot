use std::time::Duration;

use super::*;
use crate::transcript::history::tests::{text_of, transcript};

fn rows(transcript: &Transcript) -> Vec<&str> {
    (0..transcript.total())
        .filter_map(|row| text_of(transcript.row(row)))
        .collect()
}

#[test]
fn notes_nothing_without_a_prompt() {
    let now = Instant::now();
    let mut transcript = Transcript::default();

    assert!(!transcript.footnote(&[("Scope : ", "tests")], now));
    assert_eq!(transcript.total(), 0);
    assert_eq!(transcript.take_insertions(), []);
}

#[test]
fn notes_nothing_without_answers() {
    let now = Instant::now();
    let mut transcript = transcript(&["lance l'audit"], now);

    assert!(!transcript.footnote(&[], now));
    assert_eq!(rows(&transcript), ["lance l'audit"]);
}

#[test]
fn puts_the_answers_right_under_the_prompt_without_a_blank_row() {
    let now = Instant::now();
    let mut transcript = transcript(&["first", "lance l'audit"], now);

    assert!(transcript.footnote(&[("Scope : ", "tests"), ("Depth : ", "deep")], now));

    assert_eq!(
        rows(&transcript),
        [
            "first",
            "<gap>",
            "lance l'audit",
            "Scope : tests",
            "Depth : deep"
        ]
    );
    assert_eq!(transcript.exchanges(), 2);
    assert_eq!(transcript.last_opening(), Some("lance l'audit"));
}

#[test]
fn slips_the_answers_between_the_prompt_and_the_reply_already_written() {
    let now = Instant::now();
    let mut transcript = transcript(&["lance l'audit"], now);
    transcript.begin_reply(now);
    transcript.hear(Kind::Answer, "Je regarde.", now);
    transcript.end_reply(None, now);
    transcript.take_insertions();

    assert!(transcript.footnote(&[("Scope : ", "tests")], now));

    assert_eq!(
        rows(&transcript),
        ["lance l'audit", "Scope : tests", "<gap>", "Je regarde."]
    );
    assert_eq!(transcript.answer_row(0), Some(3));
    assert_eq!(
        transcript.take_insertions(),
        [Insertion { at: 1.0, rows: 1.0 }]
    );
    assert!(transcript.is_animating(now + Duration::from_millis(300)));
}

#[test]
fn keeps_the_images_of_the_prompt_above_the_answers() {
    let now = Instant::now();
    let mut transcript = transcript(&["regarde"], now);
    transcript.attach("image 1", now);

    transcript.footnote(&[("Scope : ", "tests")], now);

    assert_eq!(rows(&transcript), ["regarde", "image 1", "Scope : tests"]);
}

#[test]
fn joins_answers_given_later_to_the_same_footnote() {
    let now = Instant::now();
    let later = now + Duration::from_secs(4);
    let mut transcript = transcript(&["lance l'audit"], now);
    transcript.footnote(&[("Scope : ", "tests")], now);
    transcript.take_insertions();

    transcript.footnote(&[("Depth : ", "deep")], later);

    assert_eq!(
        rows(&transcript),
        ["lance l'audit", "Scope : tests", "Depth : deep"]
    );
    assert_eq!(transcript.entries.len(), 2);
    assert_eq!(transcript.footnoted(0), Some(later));
    assert_eq!(
        transcript.take_insertions(),
        [Insertion { at: 2.0, rows: 1.0 }]
    );
}

#[test]
fn says_when_a_prompt_has_a_footnote() {
    let now = Instant::now();
    let mut transcript = transcript(&["first", "second"], now);

    transcript.footnote(&[("Scope : ", "tests")], now);

    assert_eq!(transcript.footnoted(0), None);
    assert_eq!(transcript.footnoted(1), Some(now));
}

#[test]
fn moves_every_entry_kept_by_its_place_past_the_footnote() {
    let now = Instant::now();
    let mut transcript = transcript(&["lance l'audit"], now);
    transcript.begin_reply(now);
    transcript.hear(Kind::Answer, "Je regarde.", now);
    let tool = crate::transcript::tool::Tool {
        glyph: crate::transcript::tool::Glyph::Read,
        label: "main.rs".to_owned(),
    };
    transcript.start_tool("t1".to_owned(), tool, now);
    let running = transcript.running_tools[0].position;

    transcript.footnote(&[("Scope : ", "tests")], now);

    assert_eq!(transcript.entries[1].kind, Kind::Footnote);
    assert_eq!(transcript.prompts, [0]);
    assert_eq!(transcript.last_prompt, Some(0));
    assert_eq!(transcript.reply_start, 2);
    assert_eq!(transcript.running_tools[0].position, running + 1);
    assert!(transcript.is_in_reply(2));
    assert!(!transcript.is_in_reply(1));
}

#[test]
fn shifts_a_range_of_entries_past_an_entry_slipped_in() {
    assert_eq!(shifted(&(0..2), 2), 0..2);
    assert_eq!(shifted(&(0..3), 2), 0..4);
    assert_eq!(shifted(&(2..4), 2), 3..5);
    assert_eq!(shifted(&(3..4), 2), 4..5);
    assert_eq!(shifted(&(2..2), 2), 3..3);
}
