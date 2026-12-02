use std::sync::mpsc;

use super::*;
use crate::claude_code::listen::Kept;
use crate::claude_code::listen::tests::BEGAN_ITSELF;

const SUMMARIZED: &str = r#"{"type":"system","subtype":"compact_boundary","compact_metadata":{"trigger":"manual","pre_tokens":114145,"post_tokens":3797}}"#;
const STATUS: &str = r#"{"type":"system","subtype":"status","status":"compacting"}"#;
const RESULT: &str = r#"{"type":"result","is_error":false,"total_cost_usd":0.064}"#;

fn heard(lines: &[&str]) -> Option<Compaction> {
    heard_after(&[], lines)
}

fn heard_after(kept: &[&str], lines: &[&str]) -> Option<Compaction> {
    let (sender, receiver) = mpsc::sync_channel(QUEUED);
    let written = lines.join("\n");
    let reader = thread::spawn(move || read_lines(written.as_bytes(), &sender));
    let kept = kept
        .iter()
        .map(|line| Incoming::Line(Kept::new(line.as_bytes().to_vec())))
        .collect();
    let summarized = heard_a_summary(kept, &receiver, &PromptId::from_bits(ASKED_BITS)).unwrap();
    reader.join().unwrap();
    summarized
}

const ASKED_BITS: u128 = 0xc0;

#[test]
fn listens_past_a_turn_claude_code_began_itself_before_the_summary() {
    assert_eq!(
        heard(&[BEGAN_ITSELF, STATUS, SUMMARIZED, RESULT]),
        Some(Compaction {
            before: 114_145,
            after: 3_797
        })
    );
}

#[test]
fn hears_the_summary_claude_code_made() {
    assert_eq!(
        heard(&[STATUS, SUMMARIZED, RESULT]),
        Some(Compaction {
            before: 114_145,
            after: 3_797
        })
    );
}

#[test]
fn hears_no_summary_where_claude_code_made_none() {
    assert_eq!(heard(&[STATUS, RESULT]), None);
    assert_eq!(heard(&["Warning: not JSON", STATUS]), None);
    assert_eq!(heard(&[]), None);
}

#[test]
fn stops_listening_at_the_result() {
    assert_eq!(heard(&[RESULT, SUMMARIZED]), None);
}

#[test]
fn hears_first_what_came_before_the_prompt() {
    assert_eq!(
        heard_after(&[STATUS, SUMMARIZED], &[RESULT]),
        Some(Compaction {
            before: 114_145,
            after: 3_797
        })
    );
    assert_eq!(heard_after(&[RESULT], &[SUMMARIZED]), None);
}

#[test]
fn hands_back_the_error_that_ended_the_reading() {
    let (sender, receiver) = mpsc::sync_channel(QUEUED);
    sender
        .send(Incoming::Ended(Err(io::Error::other("broken"))))
        .unwrap();

    assert!(heard_a_summary(Vec::new(), &receiver, &PromptId::from_bits(ASKED_BITS)).is_err());
}

#[test]
fn hides_what_was_not_named_before_summarizing_too() {
    use crate::claude_code::tests::{received, speaking_the_protocol, when_named};

    let claude = speaking_the_protocol("summary-hidden");
    let mut chat = when_named(claude.chat());

    chat.summarize(None, &Cancellation::new()).unwrap();

    let received = received(&claude);
    let subtypes: Vec<&str> = received
        .iter()
        .filter_map(|line| line["request"]["subtype"].as_str())
        .collect();
    assert_eq!(
        subtypes,
        ["initialize", "get_skills_dialog", "apply_flag_settings"]
    );
    assert_eq!(received.last().unwrap()["message"]["content"], "/compact");
    assert_eq!(
        chat.unannounced,
        Some(Compaction {
            before: 401_000,
            after: 8_000
        })
    );
}

#[test]
fn a_summary_between_two_prompts_leaves_every_loaded_skill_out() {
    use crate::claude_code::tests::{speaking_the_protocol, when_named};

    let claude = speaking_the_protocol("summary-skills");
    let mut chat = when_named(claude.chat());
    chat.load_skill("simplify", true);
    chat.in_context = serde_json::from_value(serde_json::json!(["simplify"])).unwrap();

    chat.summarize(None, &Cancellation::new()).unwrap();

    assert!(chat.in_context.is_empty());
    assert!(!chat.loaded_skills()[0].in_context);
}

#[test]
fn a_summary_that_did_not_happen_keeps_the_loaded_skills() {
    use crate::claude_code::tests::FakeClaude;

    let claude = FakeClaude::running(
        "summary-none",
        &format!("#!/bin/sh\nIFS= read -r prompt\nprintf '%s\\n' '{RESULT}'\n"),
    );
    let mut chat = claude.chat();
    chat.in_context = serde_json::from_value(serde_json::json!(["simplify"])).unwrap();

    chat.summarize(None, &Cancellation::new()).unwrap();

    assert!(chat.in_context.holds("simplify"));
}
