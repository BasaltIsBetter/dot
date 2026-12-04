use std::time::Duration;

use super::*;

fn rows_of(entry: &Entry) -> Vec<&str> {
    (0..entry.row_count())
        .map(|row| &entry.text[entry.row(row)])
        .collect()
}

fn noted(answers: &[(&str, &str)], columns: usize) -> Entry {
    let mut entry = Entry::footnote(TextWidth::new(columns));
    entry.add_answers(answers, Instant::now(), TextWidth::new(columns));
    entry
}

#[test]
fn lays_a_single_answer_on_one_row() {
    let entry = noted(&[("Scope : ", "tests")], 40);

    assert_eq!(rows_of(&entry), ["Scope : tests"]);
    assert_eq!(entry.kind, Kind::Footnote);
    let mut labels = entry.footnote_answers().unwrap().labels();
    assert_eq!((labels.next(), labels.next()), (Some(0..8), None));
}

#[test]
fn gives_each_answer_a_row_of_its_own() {
    let entry = noted(&[("Scope : ", "tests"), ("Depth : ", "deep")], 40);

    assert_eq!(rows_of(&entry), ["Scope : tests", "Depth : deep"]);
    assert_eq!(
        entry
            .footnote_answers()
            .unwrap()
            .labels()
            .collect::<Vec<_>>(),
        [0..8, 14..22]
    );
}

#[test]
fn wraps_a_long_answer_two_columns_narrower_than_the_text() {
    let entry = noted(&[("Scope: ", "every crate of the workspace")], 14);

    assert_eq!(
        rows_of(&entry),
        ["Scope: every ", "crate of the ", "workspace"]
    );
    assert!(rows_of(&entry).iter().all(|row| row.trim_end().len() <= 12));
}

#[test]
fn rewraps_at_a_new_width() {
    let mut entry = noted(&[("Scope: ", "every crate of the workspace")], 14);

    entry.rewrap(TextWidth::new(60));

    assert_eq!(rows_of(&entry), ["Scope: every crate of the workspace"]);
}

#[test]
fn keeps_each_answer_on_its_own_line_whatever_it_holds() {
    let entry = noted(&[("Note: ", "one\ntwo\r\nthree")], 60);

    assert_eq!(rows_of(&entry), ["Note: one two three"]);
}

#[test]
fn joins_later_answers_and_finds_the_answer_a_row_belongs_to() {
    let first = Instant::now();
    let later = first + Duration::from_secs(5);
    let mut entry = Entry::footnote(TextWidth::new(40));
    entry.add_answers(&[("A: ", "x")], first, TextWidth::new(40));
    entry.add_answers(&[("B: ", "y")], later, TextWidth::new(40));
    let footnote = entry.footnote_answers().unwrap();

    assert_eq!(rows_of(&entry), ["A: x", "B: y"]);
    assert_eq!(footnote.holding(0).unwrap().at, first);
    assert_eq!(footnote.holding(3).unwrap().at, first);
    assert_eq!(footnote.holding(5).unwrap().at, later);
    assert_eq!(footnote.last_at(), Some(later));
}

#[test]
fn notes_nothing_on_an_entry_that_is_not_a_footnote() {
    let mut entry = Entry::new(Kind::Prompt, "hello", Instant::now(), TextWidth::new(40));

    entry.add_answers(&[("A: ", "x")], Instant::now(), TextWidth::new(40));

    assert_eq!(entry.text, "hello");
    assert!(entry.footnote_answers().is_none());
}
