use std::time::Instant;

use super::*;
use crate::neighbours::registry::Registry;
use crate::neighbours::registry::tests::{begin, named, two_sessions};

#[test]
fn hands_a_message_over_once_at_the_next_reply_with_its_writer() {
    let (mut registry, first, second) = two_sessions();
    let now = Instant::now();

    let sent = registry.send(first, " session 2 ", "  I am reworking chat.rs  ");
    let briefing = begin(&mut registry, second, now).unwrap();
    let again = begin(&mut registry, second, now);

    assert_eq!(
        sent,
        Ok(Sent {
            to: "Session 2".to_owned()
        })
    );
    assert_eq!(
        briefing.messages,
        [Message {
            from: Some("Dot".to_owned()),
            text: "I am reworking chat.rs".to_owned(),
        }]
    );
    assert_eq!(again, None);
}

#[test]
fn a_message_handed_over_is_not_handed_over_again() {
    let (mut registry, first, second) = two_sessions();
    let now = Instant::now();
    registry.send(first, "Session 2", "hello").unwrap();
    begin(&mut registry, second, now);

    assert_eq!(begin(&mut registry, second, now), None);
}

#[test]
fn keeps_twenty_messages_waiting_at_most_dropping_the_oldest() {
    let (mut registry, first, second) = two_sessions();
    for number in 0..=MOST_WAITING {
        registry
            .send(first, "Session 2", &number.to_string())
            .unwrap();
    }

    let messages = begin(&mut registry, second, Instant::now())
        .unwrap()
        .messages;

    assert_eq!(messages.len(), MOST_WAITING);
    assert_eq!(messages[0].text, "1");
    assert_eq!(messages[MOST_WAITING - 1].text, MOST_WAITING.to_string());
}

#[test]
fn turns_control_characters_of_a_message_into_blanks() {
    let (mut registry, first, second) = two_sessions();

    registry.send(first, "Session 2", "wait\nfor\tme").unwrap();

    let messages = begin(&mut registry, second, Instant::now())
        .unwrap()
        .messages;
    assert_eq!(messages[0].text, "wait for me");
}

#[test]
fn refuses_an_empty_message_and_one_too_long() {
    let (mut registry, first, _) = two_sessions();
    let longest = "é".repeat(Message::LONGEST);
    let longer = "é".repeat(Message::LONGEST + 1);

    assert_eq!(
        registry.send(first, "Session 2", " \n\t "),
        Err(SendError::Empty)
    );
    assert_eq!(
        registry.send(first, "Session 2", &longer),
        Err(SendError::TooLong)
    );
    assert!(registry.send(first, "Session 2", &longest).is_ok());
}

#[test]
fn a_session_alone_has_nobody_to_write_to() {
    let mut registry = Registry::default();
    let only = named(&mut registry, "Dot");
    let closed = named(&mut registry, "Session 2");
    registry.leave(closed);

    assert_eq!(
        registry.send(only, "Session 2", "hi"),
        Err(SendError::Alone)
    );
}

#[test]
fn an_unknown_name_lists_the_names_of_the_other_sessions() {
    let (mut registry, first, _) = two_sessions();
    let third = named(&mut registry, "Docs");
    registry.join();
    registry.leave(third);
    named(&mut registry, "Tests");

    assert_eq!(
        registry.send(first, "Session 9", "hi"),
        Err(SendError::Unknown {
            names: vec!["Session 2".to_owned(), "Tests".to_owned()],
        })
    );
}

#[test]
fn refuses_a_name_two_sessions_share_and_the_writer_s_own() {
    let (mut registry, first, _) = two_sessions();
    named(&mut registry, "session 2");

    assert_eq!(
        registry.send(first, "Session 2", "hi"),
        Err(SendError::Ambiguous)
    );
    assert_eq!(registry.send(first, "DOT", "hi"), Err(SendError::ToItself));
}

#[test]
fn writes_to_another_session_that_has_the_writer_s_name() {
    let mut registry = Registry::default();
    let first = named(&mut registry, "Dot");
    let second = named(&mut registry, "Dot");

    assert!(registry.send(first, "Dot", "hi").is_ok());
    assert_eq!(
        begin(&mut registry, second, Instant::now())
            .unwrap()
            .messages
            .len(),
        1
    );
}
