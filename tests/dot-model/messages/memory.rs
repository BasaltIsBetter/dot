use dot_api::{Effort, Model};
use proptest::prelude::*;

use super::*;

const CONVERSATION: &str = r#"{"role":"user","content":"Salut"},{"role":"assistant","content":[{"type":"text","text":"Bonjour"}]}"#;

fn fresh() -> MessagesChat {
    MessagesChat::new(Model::OPUS_5_5, Effort::High)
}

#[test]
fn takes_up_a_conversation_the_user_opened() {
    let mut chat = fresh();

    chat.take_up(CONVERSATION.as_bytes().to_vec());

    assert_eq!(chat.history(), CONVERSATION.as_bytes());
}

#[test]
fn refuses_what_is_not_a_conversation() {
    for kept in [
        "",
        "not json",
        r#"{"role":"user","content":"a"}],"model":"other","messages":["#,
        r#"{"role":"assistant","content":"I start"}"#,
        r#"{"role":"system","content":"a"}"#,
        r#"{"role":"user"}"#,
        r#"{"role":"user","content":"a","model":"other"}"#,
        r#"{"role":"user","content":"a"},"#,
        r#""a string""#,
    ] {
        let mut chat = fresh();
        chat.take_up(CONVERSATION.as_bytes().to_vec());

        chat.take_up(kept.as_bytes().to_vec());

        assert_eq!(chat.history(), CONVERSATION.as_bytes(), "{kept}");
    }
}

#[test]
fn an_empty_conversation_is_nothing_to_take_up() {
    assert!(!is_a_conversation(b""));
    assert!(is_a_conversation(br#"{"role":"user","content":"a"}"#));
}

#[test]
fn a_conversation_taken_up_remembers_whether_it_reached_the_web() {
    let mut chat = MessagesChat::new(Model::OPUS_5_5, Effort::High);
    chat.take_up(
        br#"{"role":"user","content":"a"},{"role":"assistant","content":[{"type":"server_tool_use","id":"s","name":"web_search","input":{}}]}"#
            .to_vec(),
    );
    assert!(chat.reached_the_web);

    chat.take_up(br#"{"role":"user","content":"a"}"#.to_vec());
    assert!(!chat.reached_the_web);
}

#[test]
fn takes_up_a_conversation_whose_texts_hold_commas_quotes_and_brackets() {
    let tricky = r#"{"role":"user","content":"a, \"b\", [c], {d}, \\"},{"role":"assistant","content":[{"type":"text","text":"],},\\\","}]}"#;

    assert!(is_a_conversation(tricky.as_bytes()));
    assert!(is_a_conversation(
        r#"{"role":"user","content":"a"} , {"role":"assistant","content":"b"}"#.as_bytes()
    ));
}

#[test]
fn refuses_a_message_cut_in_the_middle() {
    for cut in [
        r#"{"role":"user","content":"a"},{"role":"assistant","content":"b"#,
        r#"{"role":"user","content":"a\"#,
        r#"{"role":"user","content":"a"},{"role":"assistant","content":[{"type":"text""#,
    ] {
        assert!(!is_a_conversation(cut.as_bytes()), "{cut}");
    }
}

#[test]
fn starts_a_new_round_each_time_a_history_is_taken_up() {
    let mut chat = fresh();
    let first = chat.round();

    chat.take_up(CONVERSATION.as_bytes().to_vec());
    let taken = chat.round();
    chat.take_up(b"not json".to_vec());

    assert_ne!(taken, first);
    assert_ne!(chat.round(), taken);
}

fn message() -> impl Strategy<Value = (bool, String)> {
    (any::<bool>(), any::<String>())
}

proptest! {
    #[test]
    fn takes_up_any_history_written_message_by_message_and_nothing_cut(
        first in any::<String>(),
        rest in prop::collection::vec(message(), 0..6),
    ) {
        let mut history = Vec::new();
        let mut written = vec![serde_json::to_vec(&serde_json::json!({"role": "user", "content": first})).unwrap()];
        for (assistant, text) in rest {
            let role = if assistant { "assistant" } else { "user" };
            written.push(serde_json::to_vec(&serde_json::json!({"role": role, "content": [{"type": "text", "text": text}]})).unwrap());
        }
        for (index, message) in written.iter().enumerate() {
            if index > 0 {
                history.push(SEPARATOR);
            }
            history.extend_from_slice(message);
        }

        prop_assert!(is_a_conversation(&history));
        prop_assert!(!is_a_conversation(&history[..history.len() - 1]));
    }

    #[test]
    fn never_panics_on_any_bytes(bytes in prop::collection::vec(any::<u8>(), 0..512)) {
        is_a_conversation(&bytes);
    }
}
