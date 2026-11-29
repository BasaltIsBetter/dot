use serde_json::json;

use super::*;
use crate::claude_code::control::tests::request;

fn answered(decision: Option<Decision>) -> Value {
    let mut written = Vec::new();
    request("Bash", json!({"command": "ls"}))
        .answer(decision, &mut written)
        .unwrap();
    assert_eq!(written.last(), Some(&b'\n'));
    serde_json::from_slice(&written).unwrap()
}

#[test]
fn answers_on_one_line_as_claude_code_expects() {
    assert_eq!(
        answered(Some(Decision::Allow)),
        json!({"type": "control_response", "response": {"subtype": "success",
            "request_id": "req-1",
            "response": {"behavior": "allow", "updatedInput": {"command": "ls"}}}})
    );
    assert_eq!(
        answered(Some(Decision::Deny)),
        json!({"type": "control_response", "response": {"subtype": "success",
            "request_id": "req-1",
            "response": {"behavior": "deny", "message": USER_REFUSED_THE_TOOL,
                "interrupt": false}}})
    );
    assert_eq!(
        answered(None),
        json!({"type": "control_response", "response": {"subtype": "error",
            "request_id": "req-1", "error": DOT_DOES_NOT_HANDLE_THIS_REQUEST}})
    );
}

#[test]
fn answers_with_the_id_claude_code_gave_whatever_its_type() {
    let mut asked = request("Bash", json!({"command": "ls"}));
    asked.request_id = json!(5);
    let mut written = Vec::new();

    asked.answer(None, &mut written).unwrap();

    let answered: Value = serde_json::from_slice(&written).unwrap();
    assert_eq!(answered["response"]["request_id"], json!(5));
}

#[test]
fn refuses_with_the_reason_dot_gives_claude() {
    let mut written = Vec::new();

    request("Write", json!({"file_path": "/p/a.rs"}))
        .refuse("Session 2 changed it", &mut written)
        .unwrap();

    let answered: Value = serde_json::from_slice(&written).unwrap();
    assert_eq!(
        answered["response"]["response"],
        json!({"behavior": "deny", "message": "Session 2 changed it", "interrupt": false})
    );
}

#[test]
fn hands_back_what_dot_s_own_server_answered() {
    let mut written = Vec::new();
    let served = json!({"jsonrpc": "2.0", "id": 1, "result": {}});

    request("Bash", json!({}))
        .serve(&served, &mut written)
        .unwrap();

    let answered: Value = serde_json::from_slice(&written).unwrap();
    assert_eq!(answered["type"], "control_response");
    assert_eq!(answered["response"]["subtype"], "success");
    assert_eq!(answered["response"]["request_id"], "req-1");
    assert_eq!(
        answered["response"]["response"],
        json!({"mcp_response": served})
    );
    assert_eq!(written.last(), Some(&b'\n'));
}
