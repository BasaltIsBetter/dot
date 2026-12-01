use proptest::prelude::*;
use serde_json::{Map, Value};

use super::*;

const TASK_STARTED: &str = r#"{"type":"system","subtype":"task_started","task_id":"ace55","tool_use_id":"toolu_01Ue","description":"List files in current folder","subagent_type":"general-purpose","is_backgrounded":false,"prompt":"Run ls"}"#;
const TASK_NOTIFICATION: &str = r#"{"type":"system","subtype":"task_notification","task_id":"ace55","tool_use_id":"toolu_01Ue","status":"completed","summary":"The ls lists one file:\n\n- a.txt","usage":{"total_tokens":46055,"tool_uses":1,"duration_ms":4945}}"#;
const BACKGROUND_AGENT_STARTED: &str = r#"{"type":"system","subtype":"task_started","task_id":"a930e512895d3b8a4","run_id":"0mx2ejc5v-74578e53","tool_use_id":"toolu_01UmX1","description":"Run sleep and echo","subagent_type":"general-purpose","is_backgrounded":true,"spawn_depth":1,"task_type":"local_agent","prompt":"Run sleep 15"}"#;
const COMMAND_STARTED: &str = r#"{"type":"system","subtype":"task_started","task_id":"bk4w8bkld","run_id":"0mx2ev13a","tool_use_id":"toolu_01WTZv","description":"Wait 30 seconds","is_backgrounded":false,"task_type":"local_bash"}"#;
const COMMAND_OF_AN_AGENT_ENDED: &str = r#"{"type":"system","subtype":"task_notification","task_id":"b21rlen5w","run_id":"0mx2euwgh","owned_by_subagent":true,"tool_use_id":"toolu_015Kjn","status":"completed","output_file":"","summary":"Sleep 4 seconds then echo A-done"}"#;
const REQUESTING: &str = r#"{"type":"system","subtype":"status","status":"requesting","uuid":"5e24","session_id":"7f04437d-11ea-4da8-a0a5-e7ceeaa371e6"}"#;

fn about_an_agent(line: &str) -> Option<AgentLine> {
    match parse(line.as_bytes()).unwrap() {
        Line::Agent(agent) => Some(agent),
        _ => None,
    }
}

fn notification(status: &str) -> String {
    format!(
        r#"{{"type":"system","subtype":"task_notification","task_id":"ace55","tool_use_id":"toolu_01Ue","status":"{status}","summary":"Done."}}"#
    )
}

fn ending(line: &str) -> Option<ToolEnd> {
    match about_an_agent(line)? {
        AgentLine::Reported { end, .. } => Some(end),
        _ => None,
    }
}

#[test]
fn reads_an_agent_that_starts_with_its_task_and_its_kind() {
    assert_eq!(
        about_an_agent(TASK_STARTED),
        Some(AgentLine::Started {
            tool: "toolu_01Ue".to_owned(),
            task: "ace55".to_owned(),
            kind: "general-purpose".to_owned(),
        })
    );
}

#[test]
fn reads_an_agent_claude_code_runs_in_the_background() {
    assert_eq!(
        about_an_agent(BACKGROUND_AGENT_STARTED),
        Some(AgentLine::Started {
            tool: "toolu_01UmX1".to_owned(),
            task: "a930e512895d3b8a4".to_owned(),
            kind: "general-purpose".to_owned(),
        })
    );
}

#[test]
fn reads_the_report_of_an_agent_that_finished() {
    assert_eq!(
        about_an_agent(TASK_NOTIFICATION),
        Some(AgentLine::Reported {
            tool: "toolu_01Ue".to_owned(),
            task: "ace55".to_owned(),
            text: "The ls lists one file:\n\n- a.txt".to_owned(),
            end: ToolEnd::Done(Detail::Nothing),
        })
    );
}

#[test]
fn reads_how_an_agent_ended_from_its_status() {
    assert_eq!(
        ending(&notification("completed")),
        Some(ToolEnd::Done(Detail::Nothing))
    );
    assert_eq!(ending(&notification("failed")), Some(ToolEnd::Failed));
    assert_eq!(ending(&notification("stopped")), Some(ToolEnd::Stopped));
    assert_eq!(ending(&notification("killed")), Some(ToolEnd::Stopped));
    assert_eq!(
        ending(&notification("unheard-of")),
        Some(ToolEnd::Done(Detail::Nothing))
    );
}

#[test]
fn a_command_claude_code_follows_as_a_task_is_no_agent() {
    assert_eq!(about_an_agent(COMMAND_STARTED), None);
}

#[test]
fn what_an_agent_runs_on_its_own_is_no_agent_of_claude() {
    let agent_of_an_agent = BACKGROUND_AGENT_STARTED.replace(
        r#""is_backgrounded""#,
        r#""owned_by_subagent":true,"is_backgrounded""#,
    );

    assert_eq!(about_an_agent(COMMAND_OF_AN_AGENT_ENDED), None);
    assert_eq!(about_an_agent(&agent_of_an_agent), None);
}

#[test]
fn an_agent_that_runs_elsewhere_than_on_the_mac_is_not_followed() {
    let remote = BACKGROUND_AGENT_STARTED.replace("local_agent", "remote_agent");

    assert_eq!(about_an_agent(&remote), None);
}

#[test]
fn a_task_line_that_names_no_call_is_only_about_the_session() {
    let line = r#"{"type":"system","subtype":"task_started","session_id":"x"}"#;
    let without_task = TASK_STARTED.replace(r#""task_id":"ace55","#, "");

    assert!(matches!(
        parse(line.as_bytes()).unwrap(),
        Line::System {
            compaction: None,
            ..
        }
    ));
    assert_eq!(about_an_agent(&without_task), None);
}

#[test]
fn reads_that_claude_code_sends_a_request() {
    let other_status = REQUESTING.replace(r#""requesting""#, r#""compacting""#);
    let elsewhere = REQUESTING.replace(r#""subtype":"status""#, r#""subtype":"init""#);

    assert!(matches!(
        parse(REQUESTING.as_bytes()).unwrap(),
        Line::Requesting
    ));
    assert!(matches!(
        parse(other_status.as_bytes()).unwrap(),
        Line::System { .. }
    ));
    assert!(matches!(
        parse(elsewhere.as_bytes()).unwrap(),
        Line::System { .. }
    ));
}

#[test]
fn reads_a_summary_only_on_a_compact_boundary() {
    let boundary = r#"{"type":"system","subtype":"compact_boundary","compact_metadata":{"pre_tokens":412000,"post_tokens":131000}}"#;
    let other = r#"{"type":"system","subtype":"status","compact_metadata":{"pre_tokens":1,"post_tokens":1}}"#;

    let Line::System { compaction, .. } = parse(boundary.as_bytes()).unwrap() else {
        panic!("not a system line");
    };
    let Line::System {
        compaction: none, ..
    } = parse(other.as_bytes()).unwrap()
    else {
        panic!("not a system line");
    };

    assert_eq!(
        compaction,
        Some(Compaction {
            before: 412_000,
            after: 131_000
        })
    );
    assert_eq!(none, None);
}

fn system_line(fields: &[(&str, Option<Value>)]) -> Vec<u8> {
    let mut line = Map::new();
    line.insert("type".to_owned(), Value::from("system"));
    for (name, value) in fields {
        if let Some(value) = value {
            line.insert((*name).to_owned(), value.clone());
        }
    }
    serde_json::to_vec(&line).unwrap()
}

proptest! {
    #[test]
    fn reads_a_task_as_an_agent_of_claude_only_when_it_names_its_task_and_its_call(
        subtype in prop::sample::select(vec![
            "task_started", "task_notification", "task_progress", "status", "init",
        ]),
        task in proptest::option::of("[a-z0-9]{1,8}"),
        call in proptest::option::of("toolu_[A-Za-z0-9]{1,6}"),
        kind in proptest::option::of("[a-z-]{1,12}"),
        task_type in proptest::option::of(prop::sample::select(vec![
            "local_agent", "local_bash", "remote_agent",
        ])),
        owned_by_subagent in any::<bool>(),
        status in proptest::option::of(prop::sample::select(vec![
            "requesting", "compacting", "completed", "failed", "stopped", "killed",
        ])),
    ) {
        let line = system_line(&[
            ("subtype", Some(Value::from(subtype))),
            ("task_id", task.clone().map(Value::from)),
            ("tool_use_id", call.clone().map(Value::from)),
            ("subagent_type", kind.clone().map(Value::from)),
            ("task_type", task_type.map(Value::from)),
            ("owned_by_subagent", Some(Value::from(owned_by_subagent))),
            ("status", status.map(Value::from)),
        ]);
        let names_both = task.is_some() && call.is_some() && !owned_by_subagent;
        let started = names_both
            && subtype == "task_started"
            && kind.is_some()
            && task_type.is_none_or(|listed| listed == "local_agent");
        let reported = names_both && subtype == "task_notification";
        let requesting = subtype == "status" && status == Some("requesting");

        let parsed = parse(&line).unwrap();

        match parsed {
            Line::Agent(AgentLine::Started { tool, task: started_task, .. }) => {
                prop_assert!(started);
                prop_assert_eq!(Some(tool), call);
                prop_assert_eq!(Some(started_task), task);
            }
            Line::Agent(AgentLine::Reported { tool, .. }) => {
                prop_assert!(reported);
                prop_assert_eq!(Some(tool), call);
            }
            Line::Requesting => prop_assert!(requesting),
            Line::System { .. } => prop_assert!(!started && !reported && !requesting),
            _ => prop_assert!(false, "a system line read as another kind"),
        }
    }
}
