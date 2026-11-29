use std::path::PathBuf;
use std::time::Duration;

use dot_api::Message;
use proptest::prelude::*;

use super::*;

const PROJECT: &str = "/projects/dot";

fn pair() -> (Neighbourhood, Neighbour, Neighbour) {
    let window = Neighbourhood::new();
    let first = window.join();
    let second = window.join();
    first.shown_as("Dot");
    second.shown_as("Session 2");
    (window, first, second)
}

#[test]
fn a_session_leaves_once_its_last_handle_is_dropped() {
    let (_window, first, second) = pair();
    let kept = second.clone();

    drop(second);
    let still_there = first.send("Session 2", "hi");
    drop(kept);
    let gone = first.send("Session 2", "hi");

    assert!(still_there.is_ok());
    assert_eq!(gone, Err(SendError::Alone));
}

#[test]
fn every_call_reaches_the_shared_registry() {
    let (_window, first, second) = pair();
    let folder = PathBuf::from(PROJECT);
    let file = folder.join("src/main.rs");
    let now = Instant::now();

    first.begin(Some(&folder), "rework main", now);
    second.read(&file, now);
    first.wrote(&file, now);
    let clash = second.clash(&file, now + Duration::from_secs(3));
    first.send("Session 2", "main.rs is mine for now").unwrap();
    let briefing = second.begin(Some(&folder), "go", now).unwrap();
    first.end(now);
    second.reset();
    let again = second.begin(Some(&folder), "go", now).unwrap();

    assert_eq!(
        clash,
        Some(Clash {
            by: Some("Dot".to_owned()),
            ago: Duration::from_secs(3),
        })
    );
    assert_eq!(briefing.at_work[0].changed, ["src/main.rs"]);
    assert!(briefing.at_work[0].answering);
    assert_eq!(briefing.messages[0].text, "main.rs is mine for now");
    assert!(!again.at_work[0].answering);
    second.read(&file, now);
    assert_eq!(second.clash(&file, now), None);
}

#[test]
fn a_new_name_replaces_the_old_one() {
    let (_window, first, second) = pair();

    second.shown_as("Tests");

    assert!(first.send("Tests", "hi").is_ok());
    assert!(matches!(
        first.send("Session 2", "hi"),
        Err(SendError::Unknown { .. })
    ));
}

proptest! {
    #[test]
    fn whatever_claude_writes_stays_one_bounded_line(to in ".{0,40}", text in "\\PC{0,1200}|[\\s\\S]{0,40}") {
        let (_window, first, second) = pair();

        let sent = first.send(&to, &text);
        let folder = PathBuf::from(PROJECT);
        let briefing = second.begin(Some(&folder), &text, Instant::now());

        if sent.is_ok() {
            let briefing = briefing.expect("a message was left");
            let message = &briefing.messages[0];
            prop_assert!(message.text.chars().count() <= Message::LONGEST);
            prop_assert!(!message.text.chars().any(char::is_control));
            prop_assert!(!message.text.is_empty());
        }
    }

    #[test]
    fn what_a_session_was_asked_stays_one_short_line(prompt in "[\\s\\S]{0,400}") {
        let (_window, first, second) = pair();
        let folder = PathBuf::from(PROJECT);
        let now = Instant::now();

        first.begin(Some(&folder), &prompt, now);
        let briefing = second.begin(Some(&folder), "go", now).expect("the first session answers");

        if let Some(asked) = &briefing.at_work[0].asked {
            prop_assert!(asked.chars().count() <= 80);
            prop_assert!(!asked.chars().any(char::is_control));
            prop_assert!(!asked.trim().is_empty());
        }
    }
}
