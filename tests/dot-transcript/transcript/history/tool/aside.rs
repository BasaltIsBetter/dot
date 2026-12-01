use std::time::Instant;

use crate::line::TextWidth;
use crate::transcript::entry::Kind;
use crate::transcript::history::tool::tests::{
    after, agents, change_of, command, edit, read, replying, rows_of, whole,
};
use crate::transcript::tool::Tool;

use super::*;

fn run(transcript: &mut Transcript, id: &str, tool: Tool, aside: &str, now: Instant) {
    transcript.start_tool(id.into(), tool, now);
    transcript.end_tool(id, Some(whole(aside)), now);
}

fn last_rows(transcript: &Transcript, count: usize) -> Vec<Option<&str>> {
    let rows = rows_of(transcript);
    rows[rows.len() - count..].to_vec()
}

fn holding<'a>(transcript: &'a Transcript, text: &str) -> &'a Entry {
    transcript
        .entries
        .iter()
        .find(|entry| entry.text == text)
        .unwrap()
}

#[test]
fn a_command_right_after_another_takes_its_row() {
    let start = Instant::now();
    let mut transcript = replying("test it", start);
    transcript.hear(Kind::Answer, "Two commands.", start);
    run(&mut transcript, "t1", command("a"), "⌘ a  ✓", start);
    let total = transcript.total();

    run(
        &mut transcript,
        "t2",
        command("b"),
        "⌘ b  ✓",
        after(start, 10),
    );

    assert_eq!(transcript.total(), total);
    assert_eq!(last_rows(&transcript, 2), [Some("<gap>"), Some("⌘ b  ✓")]);
    let replaced = holding(&transcript, "⌘ b  ✓").replaced().unwrap();
    assert_eq!(replaced.before, "⌘ a  ✓");
    assert_eq!(replaced.at, after(start, 10));
    assert!(transcript.is_fresh(after(start, 1_000)));
}

#[test]
fn commands_in_a_row_keep_one_row_the_last_one_to_end_on_it() {
    let start = Instant::now();
    let mut transcript = replying("test it", start);
    transcript.hear(Kind::Answer, "Three commands.", start);

    run(&mut transcript, "t1", command("a"), "⌘ a  ✓", start);
    transcript.start_tool("t2".into(), read("lib.rs"), after(start, 5));
    transcript.end_tool("t2", None, after(start, 6));
    run(
        &mut transcript,
        "t3",
        command("b"),
        "⌘ b  ✓",
        after(start, 10),
    );
    run(
        &mut transcript,
        "t4",
        command("c"),
        "⌘ c  ✓",
        after(start, 20),
    );

    assert_eq!(
        last_rows(&transcript, 3),
        [Some("Three commands."), Some("<gap>"), Some("⌘ c  ✓")]
    );
}

#[test]
fn a_line_that_takes_more_rows_than_the_one_it_replaced_moves_what_follows() {
    let start = Instant::now();
    let mut transcript = replying("test it", start);
    transcript.rewrap(TextWidth::new(10), 0.0, start);
    transcript.hear(Kind::Answer, "Go.", start);
    run(&mut transcript, "t1", command("a"), "⌘ a  ✓", start);
    let total = transcript.total();

    run(
        &mut transcript,
        "t2",
        command("b"),
        "⌘ cargo test  ✓",
        after(start, 10),
    );

    assert_eq!(transcript.total(), total + 1);
    assert_eq!(
        last_rows(&transcript, 2),
        [Some("⌘ cargo "), Some("test  ✓")]
    );
}

#[test]
fn text_between_two_commands_keeps_both_lines() {
    let start = Instant::now();
    let mut transcript = replying("test it", start);
    transcript.hear(Kind::Answer, "First.", start);
    run(&mut transcript, "t1", command("a"), "⌘ a  ✓", start);
    transcript.hear(Kind::Answer, "Then.", after(start, 5));

    run(
        &mut transcript,
        "t2",
        command("b"),
        "⌘ b  ✓",
        after(start, 10),
    );

    assert_eq!(
        last_rows(&transcript, 5),
        [
            Some("⌘ a  ✓"),
            Some("<gap>"),
            Some("Then."),
            Some("<gap>"),
            Some("⌘ b  ✓")
        ]
    );
}

#[test]
fn a_change_between_two_commands_keeps_both_lines() {
    let start = Instant::now();
    let mut transcript = replying("fix it", start);
    transcript.hear(Kind::Answer, "Fixing.", start);
    run(&mut transcript, "t1", command("a"), "⌘ a  ✓", start);
    transcript.start_tool("t2".into(), edit("a.rs"), after(start, 5));
    transcript.change_tool("t2", change_of("src/a.rs"), after(start, 5));
    transcript.end_tool("t2", None, after(start, 6));

    run(
        &mut transcript,
        "t3",
        command("b"),
        "⌘ b  ✓",
        after(start, 10),
    );

    let rows = rows_of(&transcript);
    assert!(rows.contains(&Some("⌘ a  ✓")), "{rows:?}");
    assert_eq!(rows.last(), Some(&Some("⌘ b  ✓")));
}

#[test]
fn a_command_never_takes_the_line_of_an_agent_nor_an_agent_that_of_a_command() {
    let start = Instant::now();
    let mut transcript = replying("test it", start);
    transcript.hear(Kind::Answer, "Mixed.", start);

    run(&mut transcript, "t1", command("a"), "⌘ a  ✓", start);
    run(
        &mut transcript,
        "t2",
        agents("explore"),
        "⧉ explore · 3 s",
        after(start, 5),
    );
    run(
        &mut transcript,
        "t3",
        command("b"),
        "⌘ b  ✓",
        after(start, 10),
    );

    assert_eq!(
        last_rows(&transcript, 3),
        [Some("⌘ a  ✓"), Some("⧉ explore · 3 s"), Some("⌘ b  ✓")]
    );
}

fn owned(rows: Vec<Option<&str>>) -> Vec<Option<String>> {
    rows.into_iter().map(|row| row.map(str::to_owned)).collect()
}

#[test]
fn an_agent_that_ends_after_more_was_written_sums_itself_up_at_the_end() {
    let start = Instant::now();
    let mut transcript = replying("look around", start);
    transcript.hear(Kind::Answer, "One agent looks.", start);
    transcript.start_tool("t1".into(), agents("explore"), start);
    transcript.hear(Kind::Answer, "Launched.", after(start, 10));
    let shown = owned(rows_of(&transcript));

    transcript.end_tool("t1", Some(whole("⧉ explore · 12 s")), after(start, 12_000));

    let rows = owned(rows_of(&transcript));
    assert_eq!(rows[..shown.len()], shown[..]);
    assert_eq!(rows.last(), Some(&Some("⧉ explore · 12 s".to_owned())));
    let lines = rows
        .iter()
        .filter(|row| row.as_deref() == Some("⧉ explore · 12 s"))
        .count();
    assert_eq!(lines, 1);
}

#[test]
fn what_claude_writes_next_follows_the_line_of_an_agent_that_ended_late() {
    let start = Instant::now();
    let mut transcript = replying("look around", start);
    transcript.start_tool("t1".into(), agents("explore"), start);
    transcript.hear(Kind::Answer, "Launched.", after(start, 10));
    transcript.end_tool("t1", Some(whole("⧉ explore · 12 s")), after(start, 12_000));

    transcript.hear(Kind::Answer, "It found two files.", after(start, 12_100));

    assert_eq!(
        last_rows(&transcript, 3),
        [
            Some("⧉ explore · 12 s"),
            Some("<gap>"),
            Some("It found two files.")
        ]
    );
}

#[test]
fn agents_that_end_in_another_order_than_they_started_keep_the_order_they_ended_in() {
    let start = Instant::now();
    let mut transcript = replying("look around", start);
    transcript.hear(Kind::Answer, "Two agents.", start);
    transcript.start_tool("t1".into(), agents("explore"), start);
    transcript.start_tool("t2".into(), agents("test"), start);
    transcript.end_tool("t2", Some(whole("⧉ test · 3 s")), after(start, 3_000));
    let shown = owned(rows_of(&transcript));

    transcript.end_tool("t1", Some(whole("⧉ explore · 9 s")), after(start, 9_000));

    let rows = owned(rows_of(&transcript));
    assert_eq!(rows[..shown.len()], shown[..]);
    assert_eq!(
        last_rows(&transcript, 2),
        [Some("⧉ test · 3 s"), Some("⧉ explore · 9 s")]
    );
}

#[test]
fn agents_that_end_in_the_order_they_started_sum_themselves_up_where_they_started() {
    let start = Instant::now();
    let mut transcript = replying("look around", start);
    transcript.hear(Kind::Answer, "Two agents.", start);
    transcript.start_tool("t1".into(), agents("explore"), start);
    transcript.start_tool("t2".into(), agents("test"), start);

    transcript.end_tool("t1", Some(whole("⧉ explore · 3 s")), after(start, 3_000));
    transcript.end_tool("t2", Some(whole("⧉ test · 9 s")), after(start, 9_000));

    let summed: Vec<&str> = transcript
        .entries
        .iter()
        .filter(|entry| entry.kind == Kind::Tool)
        .map(|entry| entry.text.as_str())
        .collect();
    assert_eq!(summed, ["⧉ explore · 3 s", "⧉ test · 9 s"]);
}

#[test]
fn a_command_that_ends_before_one_started_earlier_shares_its_row() {
    let start = Instant::now();
    let mut transcript = replying("test it", start);
    transcript.hear(Kind::Answer, "Two at once.", start);
    transcript.start_tool("t1".into(), command("a"), start);
    transcript.start_tool("t2".into(), command("b"), start);
    transcript.end_tool("t2", Some(whole("⌘ b  ✓")), after(start, 10));

    transcript.end_tool("t1", Some(whole("⌘ a  ✓")), after(start, 20));

    assert_eq!(
        last_rows(&transcript, 3),
        [Some("Two at once."), Some("<gap>"), Some("⌘ a  ✓")]
    );
}

#[test]
fn a_command_never_takes_the_line_of_an_earlier_reply() {
    let start = Instant::now();
    let mut transcript = replying("first", start);
    transcript.start_tool("t1".into(), command("a"), start);
    transcript.end_tool("t1", Some(whole("⌘ a  ✓")), start);
    transcript.end_reply(None, start);
    transcript.append("second", after(start, 5));
    transcript.begin_reply(after(start, 5));

    run(
        &mut transcript,
        "t2",
        command("b"),
        "⌘ b  ✓",
        after(start, 10),
    );

    let rows = rows_of(&transcript);
    assert!(rows.contains(&Some("⌘ a  ✓")), "{rows:?}");
    assert!(rows.contains(&Some("⌘ b  ✓")), "{rows:?}");
}

#[test]
fn a_line_replaced_after_it_settled_settles_again_once_cold() {
    let start = Instant::now();
    let mut transcript = replying("test it", start);
    transcript.hear(Kind::Answer, "Slow commands.", start);
    run(&mut transcript, "t1", command("a"), "⌘ a  ✓", start);
    transcript.start_tool("t2".into(), command("b"), after(start, 2_000));
    transcript.end_tool("t2", Some(whole("⌘ b  ✓")), after(start, 3_000));
    let replaced = holding(&transcript, "⌘ b  ✓").replaced().is_some();

    transcript.start_tool("t3".into(), command("c"), after(start, 5_000));

    assert!(replaced);
    assert_eq!(holding(&transcript, "⌘ b  ✓").replaced(), None);
}
