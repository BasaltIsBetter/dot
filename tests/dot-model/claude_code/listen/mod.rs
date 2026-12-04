use std::sync::mpsc;

use dot_api::{AgentEvent, Cancellation, Decision, Detail, Reply, ToolEnd};

use super::*;
use crate::claude_code::listen::channel::{Kept, read_lines};
use crate::tool::tests::{Answering, FakeToolbox, Untouched};

const ASKED_BITS: u128 = 0xa5c;

impl<'h, T: Toolbox> Listener<'_, 'h, T> {
    pub(crate) fn listen(&mut self, incoming: &Receiver<Incoming>) -> io::Result<Heard<'h>> {
        self.listen_after(Vec::new(), incoming, &PromptId::from_bits(ASKED_BITS))
    }
}

const ASKED: &str = r#"{"type":"control_request","request_id":"req-1","request":{"subtype":"can_use_tool","tool_name":"Bash","input":{"command":"ls"},"tool_use_id":"toolu_1"}}"#;
const ENDED: &str = r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"toolu_1","is_error":true}]}}"#;
const FAILED: &str = r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"toolu_2","is_error":true}]}}"#;
const DONE: &str = r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"toolu_3"}]},"tool_use_result":{"numFiles":2}}"#;

const RUN_LS: [&str; 4] = [
    r#"{"type":"stream_event","event":{"type":"message_start","message":{"model":"claude-opus-5-5","usage":{}}}}"#,
    r#"{"type":"stream_event","event":{"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":"toolu_1","name":"Bash","input":{}}}}"#,
    r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"{\"command\":\"ls\"}"}}}"#,
    r#"{"type":"stream_event","event":{"type":"content_block_stop","index":0}}"#,
];

pub(crate) fn arrivals(bytes: &[u8]) -> Receiver<Incoming> {
    let (sender, receiver) = mpsc::sync_channel(1_024);
    read_lines(bytes, &sender);
    receiver
}

fn heard(lines: &[&str], decision: Decision) -> (Vec<ReplyEvent>, Vec<dot_api::Permission>) {
    let (events, asked, _) = heard_and_spent(lines, decision);
    (events, asked)
}

fn heard_and_spent(
    lines: &[&str],
    decision: Decision,
) -> (Vec<ReplyEvent>, Vec<dot_api::Permission>, Reply) {
    let permissions = Answering::with(decision);
    let mut session = None;
    let mut reader = std::process::Command::new("/bin/cat")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = reader.stdin.take();
    let mut heard = Vec::new();
    let hands = Hands {
        toolbox: &mut FakeToolbox::without_folder(),
        permissions: &permissions,
        cancellation: &Cancellation::new(),
        compactor: &Untouched,
        neighbours: None,
    };
    let spent = Listener {
        session: &mut session,
        ledger: &mut Ledger::NOTHING_YET.clone(),
        in_context: &mut InContext::default(),
        stdin: &mut stdin,
        hands: &hands,
        on_event: &mut |event| {
            if !event.only_measures() {
                heard.push(event);
            }
        },
    }
    .listen(&arrivals(lines.join("\n").as_bytes()))
    .unwrap()
    .spent();
    drop(stdin);
    reader.wait().unwrap();
    (heard, permissions.asked(), spent)
}

#[test]
fn ends_a_refused_tool_as_refused_and_the_others_by_their_result() {
    let (events, asked) = heard(&[ASKED, ENDED, FAILED, DONE], Decision::Deny);

    assert_eq!(asked.len(), 1);
    assert_eq!(
        events,
        [
            ReplyEvent::ToolEnded {
                id: "toolu_1".to_owned(),
                end: ToolEnd::Refused,
            },
            ReplyEvent::ToolEnded {
                id: "toolu_2".to_owned(),
                end: ToolEnd::Failed,
            },
            ReplyEvent::ToolEnded {
                id: "toolu_3".to_owned(),
                end: ToolEnd::Done(Detail::Files(2)),
            },
        ]
    );
}

#[test]
fn an_allowed_tool_that_fails_shows_as_failed() {
    let (events, _) = heard(&[ASKED, ENDED], Decision::Allow);

    assert_eq!(
        events,
        [ReplyEvent::ToolEnded {
            id: "toolu_1".to_owned(),
            end: ToolEnd::Failed,
        }]
    );
}

#[test]
fn stops_at_the_result_line() {
    let result = r#"{"type":"result","is_error":false,"total_cost_usd":0}"#;

    let (events, asked) = heard(&[result, ASKED, DONE], Decision::Allow);

    assert_eq!(events, []);
    assert_eq!(asked, []);
}

const SESSION: &str = "3898f4c9-b1b3-480e-b180-b139f7eb2054";
const SUMMARIZED: &str = r#"{"type":"system","subtype":"compact_boundary","compact_metadata":{"trigger":"auto","pre_tokens":154908,"post_tokens":16764}}"#;

fn request_reading(input: u64, cached: u64, written: u64) -> String {
    format!(
        r#"{{"type":"stream_event","event":{{"type":"message_start","message":{{"model":"claude-opus-5-5","usage":{{"input_tokens":{input},"cache_read_input_tokens":{cached},"cache_creation_input_tokens":{written},"output_tokens":1}}}}}}}}"#
    )
}

fn base_heard(lines: &[&str], mut session: Option<SessionId>) -> Option<u64> {
    let permissions = Answering::with(Decision::Allow);
    let mut stdin = None;
    let hands = Hands {
        toolbox: &mut FakeToolbox::without_folder(),
        permissions: &permissions,
        cancellation: &Cancellation::new(),
        compactor: &Untouched,
        neighbours: None,
    };
    let heard = Listener {
        session: &mut session,
        ledger: &mut Ledger::NOTHING_YET.clone(),
        in_context: &mut InContext::default(),
        stdin: &mut stdin,
        hands: &hands,
        on_event: &mut |_| {},
    }
    .listen(&arrivals(lines.join("\n").as_bytes()))
    .unwrap();
    assert_eq!(heard.spent().base_tokens, heard.base_tokens);
    heard.base_tokens
}

#[test]
fn tells_where_claude_code_summarized_the_conversation() {
    let (events, _) = heard(&[SUMMARIZED], Decision::Allow);

    assert_eq!(
        events,
        [ReplyEvent::Compacted {
            before: 154_908,
            after: 16_764,
        }]
    );
}

#[test]
fn the_first_request_of_a_new_conversation_gives_its_base() {
    let first = request_reading(2, 649, 1_680);
    let later = request_reading(2, 2_331, 900);

    assert_eq!(base_heard(&[&first, &later], None), Some(2 + 649 + 1_680));
}

#[test]
fn a_conversation_that_goes_on_gives_no_base() {
    let request = request_reading(2, 649, 1_680);

    assert_eq!(base_heard(&[&request], SessionId::parse(SESSION)), None);
}

#[test]
fn a_request_claude_never_read_gives_no_base() {
    let unread = request_reading(0, 0, 0);
    let read = request_reading(0, 30, 0);

    assert_eq!(base_heard(&[&unread], None), None);
    assert_eq!(base_heard(&[&unread, &read], None), Some(30));
    assert_eq!(base_heard(&[SUMMARIZED], None), None);
}
fn ledger_after(lines: &[&str]) -> Ledger {
    let permissions = Answering::with(Decision::Allow);
    let (mut session, mut stdin) = (None, None);
    let mut ledger = Ledger::NOTHING_YET;
    let hands = Hands {
        toolbox: &mut FakeToolbox::without_folder(),
        permissions: &permissions,
        cancellation: &Cancellation::new(),
        compactor: &Untouched,
        neighbours: None,
    };
    Listener {
        session: &mut session,
        ledger: &mut ledger,
        in_context: &mut InContext::default(),
        stdin: &mut stdin,
        hands: &hands,
        on_event: &mut |_| {},
    }
    .listen(&arrivals(lines.join("\n").as_bytes()))
    .unwrap();
    ledger
}

#[test]
fn counts_each_request_and_each_summary_for_the_next_window() {
    let first = request_reading(2, 649, 1_680);
    let after_a_summary = request_reading(2, 100, 900);
    let text = r#"{"type":"stream_event","event":{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}}"#;

    let heard = ledger_after(&[&first, text, SUMMARIZED, &after_a_summary]);

    let mut counted = Ledger::NOTHING_YET;
    counted.request(Request {
        read: 2 + 649 + 1_680,
        written: 1_680,
        written_for_an_hour: 0,
    });
    counted.summarized();
    counted.request(Request {
        read: 2 + 100 + 900,
        written: 900,
        written_for_an_hour: 0,
    });
    assert_eq!(heard, counted);
}

const AGENT_STARTED: &str = r#"{"type":"system","subtype":"task_started","task_id":"ace55","tool_use_id":"toolu_01Ue","description":"List files in current folder","subagent_type":"general-purpose"}"#;
const AGENT_PROMPT: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"text","text":"Run ls"}]},"parent_tool_use_id":"toolu_01Ue"}"#;
const AGENT_CALLS: &str = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"toolu_01Fu","name":"Bash","input":{"command":"ls"}}],"usage":{"output_tokens":17}},"parent_tool_use_id":"toolu_01Ue"}"#;
const AGENT_RAN: &str = r#"{"type":"user","message":{"role":"user","content":[{"tool_use_id":"toolu_01Fu","type":"tool_result","content":"a.txt","is_error":false}]},"parent_tool_use_id":"toolu_01Ue","tool_use_result":{"stdout":"a.txt"}}"#;
const AGENT_REPORTED: &str = r#"{"type":"system","subtype":"task_notification","task_id":"ace55","tool_use_id":"toolu_01Ue","status":"completed","summary":"One file: a.txt"}"#;
const AGENT_HANDED_BACK: &str = r#"{"type":"user","message":{"role":"user","content":[{"tool_use_id":"toolu_01Ue","type":"tool_result","content":[{"type":"text","text":"One file: a.txt"}]}]},"parent_tool_use_id":null,"tool_use_result":{"status":"completed","agentType":"general-purpose","usage":{"output_tokens":243}}}"#;

#[test]
fn follows_an_agent_from_its_start_to_its_report() {
    let (events, _) = heard(
        &[
            AGENT_STARTED,
            AGENT_PROMPT,
            AGENT_CALLS,
            AGENT_RAN,
            AGENT_REPORTED,
            AGENT_HANDED_BACK,
        ],
        Decision::Allow,
    );

    let of_agent = |event| ReplyEvent::Agent {
        id: "toolu_01Ue".to_owned(),
        event,
    };
    assert_eq!(
        events,
        [
            of_agent(AgentEvent::Started {
                kind: "general-purpose".to_owned()
            }),
            of_agent(AgentEvent::Wrote { tokens: 17 }),
            of_agent(AgentEvent::ToolStarted {
                id: "toolu_01Fu".to_owned(),
                tool: dot_api::ToolUse {
                    kind: dot_api::ToolKind::Run,
                    subject: "ls".to_owned(),
                },
            }),
            of_agent(AgentEvent::ToolEnded {
                id: "toolu_01Fu".to_owned(),
                end: ToolEnd::Done(Detail::Nothing),
            }),
            of_agent(AgentEvent::Reported {
                text: "One file: a.txt".to_owned(),
                tokens: 243,
            }),
            ReplyEvent::ToolEnded {
                id: "toolu_01Ue".to_owned(),
                end: ToolEnd::Done(Detail::Nothing),
            },
        ]
    );
}

pub(crate) const BACKGROUND_STARTED: &str = r#"{"type":"system","subtype":"task_started","task_id":"abe3","tool_use_id":"toolu_01Wa","description":"agent A","subagent_type":"general-purpose","is_backgrounded":true,"spawn_depth":1,"task_type":"local_agent"}"#;
pub(crate) const LAUNCHED: &str = r#"{"type":"user","message":{"role":"user","content":[{"tool_use_id":"toolu_01Wa","type":"tool_result","content":[{"type":"text","text":"Async agent launched successfully."}]}]},"parent_tool_use_id":null,"tool_use_result":{"isAsync":true,"status":"async_launched","agentId":"abe3","description":"agent A"}}"#;
pub(crate) const BACKGROUND_REPORTED: &str = r#"{"type":"system","subtype":"task_notification","task_id":"abe3","tool_use_id":"toolu_01Wa","status":"completed","output_file":"/tmp/abe3.output","summary":"A-done","summary_is_report":true,"usage":{"total_tokens":44214,"tool_uses":1,"duration_ms":10331}}"#;
pub(crate) const REQUESTING: &str = r#"{"type":"system","subtype":"status","status":"requesting"}"#;
pub(crate) const FIRST_RESULT: &str =
    r#"{"type":"result","subtype":"success","is_error":false,"total_cost_usd":0.019535}"#;
pub(crate) const LAST_RESULT: &str =
    r#"{"type":"result","subtype":"success","is_error":false,"total_cost_usd":0.026730}"#;
const OVERLOADED: &str = r#"{"type":"result","subtype":"error_during_execution","is_error":true,"api_error_status":529,"total_cost_usd":0.019535}"#;
const MESSAGE_START: &str = r#"{"type":"stream_event","event":{"type":"message_start","message":{"model":"claude-opus-5-5","usage":{}}}}"#;
const TEXT_START: &str = r#"{"type":"stream_event","event":{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}}"#;
const TEXT_STOP: &str =
    r#"{"type":"stream_event","event":{"type":"content_block_stop","index":0}}"#;
const LS_STARTED_AS_A_TASK: &str = r#"{"type":"system","subtype":"task_started","task_id":"bk4w","tool_use_id":"toolu_1","description":"List files","is_backgrounded":false,"task_type":"local_bash"}"#;
const LS_ENDED_AS_A_TASK: &str = r#"{"type":"system","subtype":"task_notification","task_id":"bk4w","tool_use_id":"toolu_1","status":"completed","output_file":"","summary":"List files"}"#;
const LS_ENDED: &str = r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"toolu_1"}]},"tool_use_result":{"stdout":"a.txt"}}"#;

fn text_piece(text: &str) -> String {
    format!(
        r#"{{"type":"stream_event","event":{{"type":"content_block_delta","index":0,"delta":{{"type":"text_delta","text":"{text}"}}}}}}"#
    )
}

fn agent_a(event: AgentEvent) -> ReplyEvent {
    ReplyEvent::Agent {
        id: "toolu_01Wa".to_owned(),
        event,
    }
}

fn agent_a_ended() -> [ReplyEvent; 2] {
    [
        agent_a(AgentEvent::Reported {
            text: "A-done".to_owned(),
            tokens: 0,
        }),
        ReplyEvent::ToolEnded {
            id: "toolu_01Wa".to_owned(),
            end: ToolEnd::Done(Detail::Nothing),
        },
    ]
}

fn agent_a_started() -> ReplyEvent {
    agent_a(AgentEvent::Started {
        kind: "general-purpose".to_owned(),
    })
}

fn cost_of(result: &str) -> dot_api::Cost {
    let Ok(Line::Result(outcome)) = parse(result.as_bytes()) else {
        panic!("not a result: {result}");
    };
    outcome.cost()
}

#[test]
fn listens_past_the_end_of_a_turn_while_an_agent_works_in_the_background() {
    let piece = text_piece("Read.");
    let lines = [
        BACKGROUND_STARTED,
        LAUNCHED,
        FIRST_RESULT,
        BACKGROUND_REPORTED,
        REQUESTING,
        MESSAGE_START,
        TEXT_START,
        &piece,
        TEXT_STOP,
        LAST_RESULT,
        ASKED,
        DONE,
    ];

    let (events, asked, spent) = heard_and_spent(&lines, Decision::Allow);

    let [reported, ended] = agent_a_ended();
    assert_eq!(
        events,
        [
            agent_a_started(),
            reported,
            ended,
            ReplyEvent::Text("Read.".to_owned()),
        ]
    );
    assert_eq!(asked, []);
    assert_eq!(spent.cost, cost_of(LAST_RESULT));
}

#[test]
fn stops_at_a_failed_turn_even_while_an_agent_works() {
    let lines = [
        BACKGROUND_STARTED,
        LAUNCHED,
        OVERLOADED,
        BACKGROUND_REPORTED,
        ASKED,
    ];

    let (events, asked) = heard(&lines, Decision::Allow);

    assert_eq!(events, [agent_a_started()]);
    assert_eq!(asked, []);
}

#[test]
fn stops_at_a_turn_that_read_the_last_report() {
    let lines = [
        BACKGROUND_STARTED,
        LAUNCHED,
        BACKGROUND_REPORTED,
        REQUESTING,
        FIRST_RESULT,
        ASKED,
        LAST_RESULT,
    ];

    let (_, asked, spent) = heard_and_spent(&lines, Decision::Allow);

    assert_eq!(asked, []);
    assert_eq!(spent.cost, cost_of(FIRST_RESULT));
}

#[test]
fn listens_for_the_turn_that_reads_a_report_come_after_the_last_request() {
    let lines = [
        BACKGROUND_STARTED,
        LAUNCHED,
        REQUESTING,
        BACKGROUND_REPORTED,
        FIRST_RESULT,
        REQUESTING,
        LAST_RESULT,
        ASKED,
    ];

    let (_, asked, spent) = heard_and_spent(&lines, Decision::Allow);

    assert_eq!(asked, []);
    assert_eq!(spent.cost, cost_of(LAST_RESULT));
}

pub(crate) const STOPPED_BEFORE: &str = r#"{"type":"system","subtype":"task_notification","status":"stopped","task_id":"a6f3","summary":"Background agent \"probe\" didn't finish before the previous session ended"}"#;
pub(crate) const BEGAN_ITSELF: &str = r#"{"type":"result","subtype":"success","is_error":false,"num_turns":0,"result":"","total_cost_usd":0.011830,"origin":{"kind":"task-notification"}}"#;
const ANSWERED: &str = r#"{"type":"result","subtype":"success","is_error":false,"num_turns":1,"total_cost_usd":0.913729,"user_message_uuid":"00000000-0000-4000-8000-000000000a5c","user_message_uuids":["00000000-0000-4000-8000-000000000a5c"]}"#;
const BEGAN_WITH_THE_PROMPT: &str = r#"{"type":"result","subtype":"success","is_error":false,"num_turns":1,"total_cost_usd":0.5,"origin":{"kind":"task-notification"},"user_message_uuids":["00000000-0000-4000-8000-000000000a5c"]}"#;
const REPORT_READ: &str = r#"{"type":"result","subtype":"success","is_error":false,"num_turns":1,"total_cost_usd":0.031,"origin":{"kind":"task-notification"}}"#;

#[test]
fn listens_past_a_turn_claude_code_began_itself_before_the_prompt() {
    let piece = text_piece("Read.");
    let lines = [
        STOPPED_BEFORE,
        BEGAN_ITSELF,
        REQUESTING,
        MESSAGE_START,
        TEXT_START,
        &piece,
        TEXT_STOP,
        ANSWERED,
        ASKED,
        DONE,
    ];

    let (events, asked, spent) = heard_and_spent(&lines, Decision::Allow);

    assert_eq!(events, [ReplyEvent::Text("Read.".to_owned())]);
    assert_eq!(asked, []);
    assert_eq!(spent.cost, cost_of(ANSWERED));
}

#[test]
fn stops_at_a_turn_claude_code_began_itself_once_it_took_the_prompt_in() {
    let (_, asked, spent) = heard_and_spent(&[BEGAN_WITH_THE_PROMPT, ASKED, DONE], Decision::Allow);

    assert_eq!(asked, []);
    assert_eq!(spent.cost, cost_of(BEGAN_WITH_THE_PROMPT));
}

#[test]
fn after_the_answer_stops_at_the_turn_claude_code_began_to_read_a_report() {
    let lines = [
        BACKGROUND_STARTED,
        LAUNCHED,
        FIRST_RESULT,
        BACKGROUND_REPORTED,
        REQUESTING,
        REPORT_READ,
        ASKED,
        DONE,
    ];

    let (_, asked, spent) = heard_and_spent(&lines, Decision::Allow);

    assert_eq!(asked, []);
    assert_eq!(spent.cost, cost_of(REPORT_READ));
}

#[test]
fn ends_an_agent_only_once_claude_finished_the_block_it_was_writing() {
    let (before, after) = (text_piece("Hel"), text_piece("lo"));
    let lines = [
        BACKGROUND_STARTED,
        LAUNCHED,
        MESSAGE_START,
        TEXT_START,
        &before,
        BACKGROUND_REPORTED,
        &after,
        TEXT_STOP,
        LAST_RESULT,
    ];

    let (events, _) = heard(&lines, Decision::Allow);

    let [reported, ended] = agent_a_ended();
    assert_eq!(
        events,
        [
            agent_a_started(),
            ReplyEvent::Text("Hel".to_owned()),
            ReplyEvent::Text("lo".to_owned()),
            reported,
            ended,
        ]
    );
}

#[test]
fn hands_over_the_end_of_an_agent_even_when_the_stream_stops_mid_block() {
    let lines = [
        BACKGROUND_STARTED,
        LAUNCHED,
        MESSAGE_START,
        TEXT_START,
        BACKGROUND_REPORTED,
    ];

    let (events, _) = heard(&lines, Decision::Allow);

    let [reported, ended] = agent_a_ended();
    assert_eq!(events, [agent_a_started(), reported, ended]);
}

#[test]
fn a_command_claude_code_follows_as_a_task_ends_once_and_as_no_agent() {
    let mut lines = RUN_LS.to_vec();
    lines.extend([LS_STARTED_AS_A_TASK, LS_ENDED_AS_A_TASK, LS_ENDED]);

    let (events, _) = heard(&lines, Decision::Allow);

    assert_eq!(
        events,
        [
            ReplyEvent::ToolStarted {
                id: "toolu_1".to_owned(),
                tool: dot_api::ToolUse {
                    kind: dot_api::ToolKind::Run,
                    subject: "ls".to_owned(),
                },
            },
            ReplyEvent::ToolEnded {
                id: "toolu_1".to_owned(),
                end: ToolEnd::Done(Detail::Nothing),
            },
        ]
    );
}

fn send_ls_running(sender: &mpsc::Sender<Incoming>) {
    for line in RUN_LS {
        sender
            .send(Incoming::Line(Kept::new(line.as_bytes().to_vec())))
            .unwrap();
    }
}

fn send_piece(sender: &mpsc::Sender<Incoming>, bytes: &[u8]) {
    sender
        .send(Incoming::Piece {
            connection: 0,
            command: Some("ls".to_owned()),
            bytes: Kept::new(bytes.to_vec()),
        })
        .unwrap();
}

fn listened(receiver: &Receiver<Incoming>) -> Vec<ReplyEvent> {
    let permissions = Answering::with(Decision::Allow);
    let mut session = None;
    let mut stdin = None;
    let mut events = Vec::new();
    let hands = Hands {
        toolbox: &mut FakeToolbox::without_folder(),
        permissions: &permissions,
        cancellation: &Cancellation::new(),
        compactor: &Untouched,
        neighbours: None,
    };
    Listener {
        session: &mut session,
        ledger: &mut Ledger::NOTHING_YET.clone(),
        in_context: &mut InContext::default(),
        stdin: &mut stdin,
        hands: &hands,
        on_event: &mut |event| {
            if !event.only_measures() {
                events.push(event);
            }
        },
    }
    .listen(receiver)
    .unwrap();
    events
}

fn ls_output(lines: &[&str]) -> ReplyEvent {
    ReplyEvent::ToolOutput {
        id: "toolu_1".to_owned(),
        lines: lines.iter().map(|&line| line.to_owned()).collect(),
    }
}

#[test]
fn hands_live_pieces_over_among_the_lines_in_the_order_they_came() {
    let (sender, receiver) = mpsc::channel();
    send_ls_running(&sender);
    send_piece(&sender, b"a.txt\n");
    sender.send(Incoming::Ended(Ok(()))).unwrap();

    let events = listened(&receiver);

    assert_eq!(events.last(), Some(&ls_output(&["a.txt"])));
}

#[test]
fn shows_a_held_piece_even_while_other_lines_keep_coming() {
    let (sender, receiver) = mpsc::channel();
    send_ls_running(&sender);
    send_piece(&sender, b"a.txt\n");
    send_piece(&sender, b"b.txt\n");
    let noise = std::thread::spawn(move || {
        for _ in 0..15 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            sender
                .send(Incoming::Line(Kept::new(
                    b"not a line of Claude Code".to_vec(),
                )))
                .unwrap();
        }
        sender.send(Incoming::Ended(Ok(()))).unwrap();
    });

    let events = listened(&receiver);
    noise.join().unwrap();

    assert!(
        events.contains(&ls_output(&["a.txt", "b.txt"])),
        "{events:?}"
    );
}

#[test]
fn hands_back_the_error_that_cut_the_stream() {
    let (sender, receiver) = mpsc::channel();
    sender
        .send(Incoming::Ended(Err(io::ErrorKind::BrokenPipe.into())))
        .unwrap();
    let permissions = Answering::with(Decision::Allow);
    let (mut session, mut stdin) = (None, None);
    let hands = Hands {
        toolbox: &mut FakeToolbox::without_folder(),
        permissions: &permissions,
        cancellation: &Cancellation::new(),
        compactor: &Untouched,
        neighbours: None,
    };

    let listened = Listener {
        session: &mut session,
        ledger: &mut Ledger::NOTHING_YET.clone(),
        in_context: &mut InContext::default(),
        stdin: &mut stdin,
        hands: &hands,
        on_event: &mut |_| {},
    }
    .listen(&receiver);

    assert!(matches!(listened, Err(error) if error.kind() == io::ErrorKind::BrokenPipe));
}

#[test]
fn stops_listening_when_claude_code_can_no_longer_be_answered() {
    let permissions = Answering::with(Decision::Allow);
    let (mut session, mut stdin) = (None, None);
    let hands = Hands {
        toolbox: &mut FakeToolbox::without_folder(),
        permissions: &permissions,
        cancellation: &Cancellation::new(),
        compactor: &Untouched,
        neighbours: None,
    };

    let heard = Listener {
        session: &mut session,
        ledger: &mut Ledger::NOTHING_YET.clone(),
        in_context: &mut InContext::default(),
        stdin: &mut stdin,
        hands: &hands,
        on_event: &mut |_| {},
    }
    .listen(&arrivals(ASKED.as_bytes()));

    assert_eq!(
        heard.err().map(|error| error.kind()),
        Some(io::ErrorKind::BrokenPipe)
    );
}
