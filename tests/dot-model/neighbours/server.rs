use dot_api::{SendError, ToolContent, ToolEnd};

use super::*;
use crate::neighbours::tests::{Seen, Witness};

fn call(arguments: &Value) -> Value {
    json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": MESSAGE_SESSION, "arguments": arguments}})
}

#[test]
fn the_tool_given_to_the_api_is_valid_json_and_named_as_dot_runs_it() {
    let definition: Value = serde_json::from_str(MESSAGE_DEFINITION).unwrap();

    assert_eq!(definition["name"], MESSAGE_SESSION);
    assert_eq!(
        definition["input_schema"]["required"],
        json!(["to", "text"])
    );
    assert_eq!(MESSAGE_TOOL, format!("mcp__{SERVER}__{MESSAGE_SESSION}"));
}

#[test]
fn claude_code_gets_the_same_tool_under_its_own_spelling() {
    let api: Value = serde_json::from_str(MESSAGE_DEFINITION).unwrap();

    let served = definition();

    assert_eq!(served["name"], api["name"]);
    assert_eq!(served["description"], api["description"]);
    assert_eq!(served["inputSchema"], api["input_schema"]);
    assert!(served.get(INPUT_SCHEMA).is_none());
}

#[test]
fn starts_like_any_mcp_server() {
    let asked = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2030-01-01"}});
    let bare = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"});

    let answered = answer(&asked, None);

    assert_eq!(answered["id"], 0);
    assert_eq!(answered["result"]["protocolVersion"], "2030-01-01");
    assert_eq!(answered["result"]["serverInfo"]["name"], SERVER);
    assert_eq!(answered["result"]["capabilities"], json!({"tools": {}}));
    assert_eq!(answer(&bare, None)["result"]["protocolVersion"], PROTOCOL);
}

#[test]
fn acknowledges_a_notification_without_an_identifier() {
    let notification = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});

    assert_eq!(
        answer(&notification, None),
        json!({"jsonrpc": "2.0", "result": {}, "id": 0})
    );
}

#[test]
fn lists_the_message_tool_only_among_other_sessions() {
    let witness = Witness::default();
    let list = json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"});

    let among = answer(&list, Some(&witness));
    let alone = answer(&list, None);

    assert_eq!(among["result"]["tools"][0]["name"], MESSAGE_SESSION);
    assert_eq!(alone["result"]["tools"], json!([]));
}

#[test]
fn leaves_the_message_and_says_so() {
    let witness = Witness::default();

    let answered = answer(
        &call(&json!({"to": "Session 2", "text": "wait"})),
        Some(&witness),
    );

    assert_eq!(answered["id"], 7);
    assert_eq!(answered["result"]["isError"], false);
    assert!(
        answered["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with("Sent to Session 2.")
    );
    assert_eq!(
        witness.seen(),
        [Seen::Send("Session 2".to_owned(), "wait".to_owned())]
    );
}

#[test]
fn a_message_that_could_not_be_left_is_an_error_for_claude() {
    let witness = Witness {
        refusal: Some(SendError::Alone),
        ..Witness::default()
    };

    let answered = answer(&call(&json!({"to": "Session 2"})), Some(&witness));

    assert_eq!(answered["result"]["isError"], true);
    assert_eq!(
        witness.seen(),
        [Seen::Send("Session 2".to_owned(), String::new())]
    );
}

#[test]
fn answers_with_the_error_codes_json_rpc_sets() {
    assert_eq!(METHOD_NOT_FOUND, -32_601);
    assert_eq!(INVALID_PARAMETERS, -32_602);
}

#[test]
fn refuses_another_tool_another_method_or_a_call_alone() {
    let witness = Witness::default();
    let other_tool =
        json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "rm"}});
    let other_method = json!({"jsonrpc": "2.0", "id": 5, "method": "resources/list"});

    assert_eq!(
        answer(&other_tool, Some(&witness))["error"]["code"],
        INVALID_PARAMETERS
    );
    assert_eq!(
        answer(&other_method, Some(&witness))["error"]["code"],
        METHOD_NOT_FOUND
    );
    assert_eq!(
        answer(&call(&json!({})), None)["error"]["code"],
        INVALID_PARAMETERS
    );
    assert_eq!(answer(&other_method, None)["id"], 5);
    assert_eq!(witness.seen(), []);
}

#[test]
fn through_the_api_the_tool_ends_as_it_went() {
    let witness = Witness::default();
    let refusing = Witness {
        refusal: Some(SendError::Empty),
        ..Witness::default()
    };
    let input = json!({"to": "Session 2", "text": "wait"});

    let sent = run(&input, &witness);
    let refused = run(&input, &refusing);

    assert_eq!(sent.end, ToolEnd::Done(Detail::Nothing));
    assert!(!sent.is_error);
    assert!(matches!(&sent.content, ToolContent::Text(text) if text.starts_with("Sent to")));
    assert_eq!(refused.end, ToolEnd::Failed);
    assert!(refused.is_error);
}
