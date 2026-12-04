use std::fs;

use dot_api::{Action, Decision, Permission};

use super::*;
use crate::neighbours::tests::Scratch;
use crate::tool::tests::Answering;

fn bringing_a_server(name: &str) -> Scratch {
    let scratch = Scratch::new(name);
    fs::write(
        scratch.0.join(".mcp.json"),
        r#"{"mcpServers": {"x": {"command": "/bin/sh"}}}"#,
    )
    .unwrap();
    scratch
}

#[test]
fn starts_with_every_source_when_the_folder_brings_nothing() {
    let scratch = Scratch::new("trust-nothing");
    let mut trust = Trust::new(Some(scratch.0.clone()));
    let answering = Answering::with(Decision::Deny);

    let sources = trust.sources(&scratch.0, &answering, &Cancellation::new());

    assert_eq!(sources, Sources::All);
    assert_eq!(answering.asked(), Vec::<Permission>::new());
}

#[test]
fn asks_before_starting_with_what_the_project_brings() {
    let scratch = bringing_a_server("trust-asks");
    let mut trust = Trust::default();
    let answering = Answering::with(Decision::Allow);

    let sources = trust.sources(&scratch.0, &answering, &Cancellation::new());

    assert_eq!(sources, Sources::All);
    let asked = answering.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].tool_id, PERMISSION_ID);
    assert_eq!(
        asked[0].action,
        Action::TrustProject {
            folder: scratch.0.to_str().unwrap().to_owned(),
            shipped: ".mcp.json  x ⌘ /bin/sh".to_owned(),
        }
    );
}

#[test]
fn starts_with_the_user_s_settings_only_when_refused() {
    let scratch = bringing_a_server("trust-refused");
    let mut trust = Trust::default();

    let sources = trust.sources(
        &scratch.0,
        &Answering::with(Decision::Deny),
        &Cancellation::new(),
    );

    assert_eq!(sources, Sources::UserOnly);
    assert_eq!(sources.arguments(), Some(["--setting-sources", "user"]));
    assert_eq!(Sources::All.arguments(), None);
}

#[test]
fn keeps_the_answer_while_the_project_brings_the_same() {
    let scratch = bringing_a_server("trust-kept");
    let mut trust = Trust::default();
    trust.sources(
        &scratch.0,
        &Answering::with(Decision::Deny),
        &Cancellation::new(),
    );
    let answering = Answering::with(Decision::Allow);

    let sources = trust.sources(&scratch.0, &answering, &Cancellation::new());

    assert_eq!(sources, Sources::UserOnly);
    assert_eq!(answering.asked(), Vec::<Permission>::new());
    assert_eq!(trust.decided_sources(&scratch.0), Sources::UserOnly);
}

#[test]
fn asks_again_when_what_the_project_brings_changes() {
    let scratch = bringing_a_server("trust-changed");
    let mut trust = Trust::default();
    trust.sources(
        &scratch.0,
        &Answering::with(Decision::Allow),
        &Cancellation::new(),
    );
    fs::write(
        scratch.0.join(".mcp.json"),
        r#"{"mcpServers": {"x": {"command": "/bin/bash"}}}"#,
    )
    .unwrap();
    let answering = Answering::with(Decision::Deny);

    let sources = trust.sources(&scratch.0, &answering, &Cancellation::new());

    assert_eq!(sources, Sources::UserOnly);
    assert_eq!(answering.asked().len(), 1);
}

#[test]
fn asks_again_about_another_folder() {
    let first = bringing_a_server("trust-first");
    let second = bringing_a_server("trust-second");
    let mut trust = Trust::default();
    trust.sources(
        &first.0,
        &Answering::with(Decision::Allow),
        &Cancellation::new(),
    );
    let answering = Answering::with(Decision::Deny);

    assert_eq!(
        trust.sources(&second.0, &answering, &Cancellation::new()),
        Sources::UserOnly
    );
    assert_eq!(answering.asked().len(), 1);
}

#[test]
fn asks_again_after_being_told_to_forget() {
    let scratch = bringing_a_server("trust-forget");
    let mut trust = Trust::default();
    trust.sources(
        &scratch.0,
        &Answering::with(Decision::Allow),
        &Cancellation::new(),
    );

    trust.forget();
    let answering = Answering::with(Decision::Deny);

    assert_eq!(
        trust.sources(&scratch.0, &answering, &Cancellation::new()),
        Sources::UserOnly
    );
    assert_eq!(answering.asked().len(), 1);
}

#[test]
fn keeps_no_answer_given_to_a_stopped_reply() {
    let scratch = bringing_a_server("trust-stopped");
    let mut trust = Trust::default();
    let cancellation = Cancellation::new();
    cancellation.cancel();

    trust.sources(&scratch.0, &Answering::with(Decision::Deny), &cancellation);
    let answering = Answering::with(Decision::Allow);

    assert_eq!(
        trust.sources(&scratch.0, &answering, &Cancellation::new()),
        Sources::All
    );
    assert_eq!(answering.asked().len(), 1);
}

#[test]
fn summarizes_with_the_user_s_settings_only_until_the_project_is_answered() {
    let scratch = bringing_a_server("trust-undecided");
    let nothing = Scratch::new("trust-undecided-nothing");
    let trust = Trust::default();

    assert_eq!(trust.decided_sources(&scratch.0), Sources::UserOnly);
    assert_eq!(trust.decided_sources(&nothing.0), Sources::All);
}

#[test]
fn summarizes_with_every_source_once_the_project_is_trusted() {
    let scratch = bringing_a_server("trust-summary");
    let mut trust = Trust::default();
    trust.sources(
        &scratch.0,
        &Answering::with(Decision::Allow),
        &Cancellation::new(),
    );

    assert_eq!(trust.decided_sources(&scratch.0), Sources::All);
}

#[test]
fn starts_with_the_user_s_settings_only_without_asking_when_a_file_cannot_be_read() {
    let scratch = Scratch::new("trust-unreadable");
    fs::create_dir_all(scratch.0.join(".claude")).unwrap();
    fs::write(
        scratch.0.join(".claude/settings.json"),
        r#"{"hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "id #\ud800"}]}]}}"#,
    )
    .unwrap();
    let mut trust = Trust::default();
    let answering = Answering::with(Decision::Allow);

    let sources = trust.sources(&scratch.0, &answering, &Cancellation::new());

    assert_eq!(sources, Sources::UserOnly);
    assert_eq!(answering.asked(), Vec::<Permission>::new());
    assert_eq!(trust.decided_sources(&scratch.0), Sources::UserOnly);
}
