use std::time::Duration;

use dot_api::{Answer, Answers, Cancellation, Clash, Neighbours, ReplyEvent};
use serde_json::{Value, json};

use super::*;
use crate::claude_code::output::{Line, parse};
use crate::neighbours::tests::{Scratch, Seen, Witness};
use crate::tool::tests::{Answering, FakeToolbox, Untouched};

struct Answered {
    response: Value,
    asked: usize,
    refused: Vec<String>,
}

fn request(body: &Value) -> ControlRequest {
    let line = json!({"type": "control_request", "request_id": "req-1", "request": body});
    match parse(line.to_string().as_bytes()) {
        Ok(Line::Control(request)) => request,
        _ => panic!("not a control request"),
    }
}

fn answered(
    body: &Value,
    folder: &str,
    neighbours: Option<&dyn Neighbours>,
    decision: Decision,
) -> Answered {
    let permissions = Answering::with(decision);
    let hands = Hands {
        toolbox: &mut FakeToolbox::in_folder(folder),
        permissions: &permissions,
        cancellation: &Cancellation::new(),
        compactor: &Untouched,
        neighbours,
    };
    let mut written = Vec::new();
    let mut refused = Vec::new();

    answer(
        &hands,
        &request(body),
        (&mut refused, &mut |_| {}),
        &mut written,
    )
    .unwrap();

    Answered {
        response: serde_json::from_slice(&written).unwrap(),
        asked: permissions.asked().len(),
        refused,
    }
}

fn write(path: &str) -> Value {
    json!({"subtype": "can_use_tool", "tool_name": "Write", "input": {"file_path": path, "content": "x"}, "tool_use_id": "toolu_1"})
}

fn clashing() -> Witness {
    Witness {
        clash: Some(Clash {
            by: Some("Session 2".to_owned()),
            ago: Duration::from_secs(40),
        }),
        ..Witness::default()
    }
}

#[test]
fn serves_dot_s_own_mcp_server() {
    let witness = Witness::default();
    let body = json!({"subtype": "mcp_message", "server_name": "dot", "message": {"jsonrpc": "2.0", "id": 1, "method": "tools/list"}});

    let answered = answered(&body, "/project", Some(&witness), Decision::Deny);

    let inner = &answered.response["response"];
    assert_eq!(inner["subtype"], "success");
    assert_eq!(inner["request_id"], "req-1");
    assert_eq!(
        inner["response"]["mcp_response"]["result"]["tools"][1]["name"],
        "message_session"
    );
    assert_eq!(answered.asked, 0);
}

#[test]
fn answers_another_server_s_message_as_unhandled() {
    let body = json!({"subtype": "mcp_message", "server_name": "github", "message": {"jsonrpc": "2.0", "id": 1, "method": "tools/list"}});

    let answered = answered(&body, "/project", None, Decision::Allow);

    assert_eq!(answered.response["response"]["subtype"], "error");
}

#[test]
fn lets_dot_s_message_tool_run_without_asking_the_user() {
    let body = json!({"subtype": "can_use_tool", "tool_name": "mcp__dot__message_session", "mcp_server": {"name": "dot", "source": "sdk"}, "input": {"to": "Session 2", "text": "hi"}, "tool_use_id": "toolu_1"});

    let answered = answered(&body, "/project", None, Decision::Deny);

    assert_eq!(
        answered.response["response"]["response"]["behavior"],
        "allow"
    );
    assert_eq!(answered.asked, 0);
}

#[test]
fn a_server_of_the_user_named_like_dot_s_still_asks() {
    let body = json!({"subtype": "can_use_tool", "tool_name": "mcp__dot__message_session", "mcp_server": {"name": "dot", "source": "stdio"}, "input": {}, "tool_use_id": "toolu_1"});

    let answered = answered(&body, "/project", None, Decision::Deny);

    assert_eq!(
        answered.response["response"]["response"]["behavior"],
        "deny"
    );
    assert_eq!(answered.asked, 1);
    assert_eq!(answered.refused, ["toolu_1"]);
}

#[test]
fn refuses_a_write_over_another_session_s_change_without_asking() {
    let scratch = Scratch::new("answer-clash");
    let file = scratch.file("main.rs");
    let witness = clashing();
    let folder = scratch.0.to_str().unwrap();

    let answered = answered(
        &write(file.to_str().unwrap()),
        folder,
        Some(&witness),
        Decision::Allow,
    );

    let verdict = &answered.response["response"]["response"];
    assert_eq!(verdict["behavior"], "deny");
    assert!(
        verdict["message"]
            .as_str()
            .unwrap()
            .contains("Session 2 changed main.rs 40 s ago")
    );
    assert_eq!(answered.asked, 0);
    assert_eq!(answered.refused, Vec::<String>::new());
    assert_eq!(witness.seen(), [Seen::Clash(file)]);
}

#[test]
fn records_a_write_the_user_allowed() {
    let scratch = Scratch::new("answer-allowed");
    let file = scratch.file("main.rs");
    let witness = Witness::default();
    let folder = scratch.0.to_str().unwrap();

    let answered = answered(
        &write(file.to_str().unwrap()),
        folder,
        Some(&witness),
        Decision::Allow,
    );

    assert_eq!(
        answered.response["response"]["response"]["behavior"],
        "allow"
    );
    assert_eq!(answered.asked, 1);
    assert_eq!(
        witness.seen(),
        [Seen::Clash(file.clone()), Seen::Wrote(file)]
    );
}

#[test]
fn a_refused_write_is_not_recorded() {
    let scratch = Scratch::new("answer-refused");
    let file = scratch.file("main.rs");
    let witness = Witness::default();
    let folder = scratch.0.to_str().unwrap();

    let answered = answered(
        &write(file.to_str().unwrap()),
        folder,
        Some(&witness),
        Decision::Deny,
    );

    assert_eq!(answered.refused, ["toolu_1"]);
    assert_eq!(witness.seen(), [Seen::Clash(file)]);
}

#[test]
fn a_command_is_neither_checked_nor_recorded() {
    let witness = clashing();
    let body = json!({"subtype": "can_use_tool", "tool_name": "Bash", "input": {"command": "ls"}, "tool_use_id": "toolu_1"});

    let answered = answered(&body, "/project", Some(&witness), Decision::Allow);

    assert_eq!(
        answered.response["response"]["response"]["behavior"],
        "allow"
    );
    assert_eq!(witness.seen(), []);
}

#[test]
fn alone_a_write_only_asks_the_user() {
    let answered = answered(
        &write("/project/main.rs"),
        "/project",
        None,
        Decision::Allow,
    );

    assert_eq!(
        answered.response["response"]["response"]["behavior"],
        "allow"
    );
    assert_eq!(answered.asked, 1);
}

struct Questioned {
    response: Value,
    events: Vec<ReplyEvent>,
    refused: Vec<String>,
    put: usize,
    asked: usize,
}

fn questioned(body: &Value, answers: Answers) -> Questioned {
    let permissions = Answering::giving(answers);
    let hands = Hands {
        toolbox: &mut FakeToolbox::in_folder("/project"),
        permissions: &permissions,
        cancellation: &Cancellation::new(),
        compactor: &Untouched,
        neighbours: None,
    };
    let (mut written, mut refused, mut events) = (Vec::new(), Vec::new(), Vec::new());

    answer(
        &hands,
        &request(body),
        (&mut refused, &mut |event| events.push(event)),
        &mut written,
    )
    .unwrap();

    Questioned {
        response: serde_json::from_slice(&written).unwrap(),
        events,
        refused,
        put: permissions.questioned().len(),
        asked: permissions.asked().len(),
    }
}

fn asking(server: Option<Value>) -> Value {
    let mut body = json!({
        "subtype": "can_use_tool",
        "tool_name": "AskUserQuestion",
        "tool_use_id": "toolu_q",
        "input": {"questions": [{
            "question": "Which library?",
            "header": "Library",
            "multiSelect": false,
            "options": [{"label": "chrono", "description": ""}, {"label": "jiff", "description": ""}]
        }]}
    });
    if let Some(server) = server {
        body["mcp_server"] = server;
    }
    body
}

#[test]
fn hands_claude_code_the_answers_the_user_gave() {
    let given = Answers::Given(vec![Answer {
        picked: vec![1],
        own: String::new(),
    }]);

    let questioned = questioned(&asking(None), given);

    let verdict = &questioned.response["response"]["response"];
    assert_eq!(verdict["behavior"], "allow");
    assert_eq!(
        verdict["updatedInput"]["answers"],
        json!({"Which library?": "jiff"})
    );
    assert_eq!(verdict["updatedInput"]["questions"][0]["header"], "Library");
    assert_eq!(questioned.put, 1);
    assert_eq!(questioned.asked, 0);
    assert_eq!(questioned.refused, Vec::<String>::new());
    let [ReplyEvent::Answered { id, answers }] = questioned.events.as_slice() else {
        panic!("one answered event: {:?}", questioned.events);
    };
    assert_eq!(id, "toolu_q");
    assert_eq!(answers[0].picked, ["jiff"]);
}

#[test]
fn tells_claude_to_wait_when_the_user_closes_the_questions() {
    let questioned = questioned(&asking(None), Answers::Closed);

    let verdict = &questioned.response["response"]["response"];
    assert_eq!(verdict["behavior"], "deny");
    assert_eq!(verdict["message"], crate::question::QUESTIONS_CLOSED);
    assert_eq!(verdict["interrupt"], false);
    assert_eq!(questioned.refused, ["toolu_q"]);
    assert_eq!(questioned.events, Vec::<ReplyEvent>::new());
}

#[test]
fn asks_permission_for_a_server_s_tool_of_the_same_name() {
    let server = json!({"name": "elsewhere", "source": "user"});

    let questioned = questioned(&asking(Some(server)), Answers::Closed);

    assert_eq!(questioned.put, 0);
    assert_eq!(questioned.asked, 1);
}

#[test]
fn asks_permission_for_questions_it_cannot_read() {
    let mut body = asking(None);
    body["input"] = json!({"questions": []});

    let questioned = questioned(&body, Answers::Closed);

    assert_eq!(questioned.put, 0);
    assert_eq!(questioned.asked, 1);
}

fn asked_by_an_agent(arguments: &Value) -> Value {
    json!({"subtype": "mcp_message", "server_name": "dot", "message": {"jsonrpc": "2.0", "id": 12, "method": "tools/call", "params": {"name": "ask_user_question", "arguments": arguments}}})
}

fn an_agent_s_question() -> Value {
    asking(None)["input"].clone()
}

#[test]
fn puts_an_agent_s_questions_to_the_user_and_hands_back_the_answers() {
    let given = Answers::Given(vec![Answer {
        picked: vec![1],
        own: String::new(),
    }]);

    let questioned = questioned(&asked_by_an_agent(&an_agent_s_question()), given);

    let served = &questioned.response["response"]["response"]["mcp_response"];
    assert_eq!(served["id"], 12);
    assert_eq!(served["result"]["isError"], false);
    let text = served["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains(r#""Which library?"="jiff""#), "{text}");
    assert_eq!(questioned.put, 1);
    assert_eq!(questioned.asked, 0);
    assert_eq!(questioned.refused, Vec::<String>::new());
    let [ReplyEvent::Answered { answers, .. }] = questioned.events.as_slice() else {
        panic!("one answered event: {:?}", questioned.events);
    };
    assert_eq!(answers[0].picked, ["jiff"]);
}

#[test]
fn tells_an_agent_to_wait_when_the_user_closes_its_questions() {
    let questioned = questioned(&asked_by_an_agent(&an_agent_s_question()), Answers::Closed);

    let result = &questioned.response["response"]["response"]["mcp_response"]["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(
        result["content"][0]["text"],
        crate::question::QUESTIONS_CLOSED
    );
    assert_eq!(questioned.events, Vec::<ReplyEvent>::new());
}

#[test]
fn tells_an_agent_how_to_write_questions_dot_cannot_read() {
    let questioned = questioned(
        &asked_by_an_agent(&json!({"questions": []})),
        Answers::Closed,
    );

    let result = &questioned.response["response"]["response"]["mcp_response"]["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(
        result["content"][0]["text"],
        crate::question::QUESTIONS_UNREADABLE
    );
    assert_eq!(questioned.put, 0);
}

#[test]
fn lets_dot_s_question_tool_run_without_asking_the_user() {
    let body = json!({"subtype": "can_use_tool", "tool_name": "mcp__dot__ask_user_question", "mcp_server": {"name": "dot", "source": "sdk"}, "input": an_agent_s_question(), "tool_use_id": "toolu_a"});

    let questioned = questioned(&body, Answers::Closed);

    assert_eq!(
        questioned.response["response"]["response"]["behavior"],
        "allow"
    );
    assert_eq!(questioned.asked, 0);
    assert_eq!(questioned.put, 0);
}
