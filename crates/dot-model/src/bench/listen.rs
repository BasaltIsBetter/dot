use std::borrow::Cow;
use std::io::Cursor;
use std::path::Path;
use std::sync::mpsc;
use std::thread;

use dot_api::{
    Answers, Cancellation, Compactor, Decision, Origin, OutputCompaction, Permission, Permissions,
    Questions, ToolCall, ToolOutput, Toolbox,
};

use crate::bench::claude_code_output;
use crate::claude_code::{
    BenchInContext as InContext, BenchListener as Listener, BenchPromptId as PromptId, QUEUED,
    read_lines,
};
use crate::context::Ledger;
use crate::messages::Hands;

const REPLY_STARTS: &str = concat!(
    "{\"type\":\"system\",\"subtype\":\"init\",",
    "\"session_id\":\"3898f4c9-b1b3-480e-b180-b139f7eb2054\"}\n",
    "{\"type\":\"stream_event\",\"event\":{\"type\":\"message_start\",\"message\":",
    "{\"model\":\"claude-opus-5-5\",\"usage\":{\"input_tokens\":2,\"output_tokens\":1}}}}\n",
    "{\"type\":\"stream_event\",\"event\":{\"type\":\"content_block_start\",\"index\":0,",
    "\"content_block\":{\"type\":\"text\",\"text\":\"\"}}}\n",
);
const REPLY_ENDS: &str = concat!(
    "{\"type\":\"stream_event\",\"event\":{\"type\":\"content_block_stop\",\"index\":0}}\n",
    "{\"type\":\"stream_event\",\"event\":{\"type\":\"message_delta\",",
    "\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":4}}}\n",
    "{\"type\":\"stream_event\",\"event\":{\"type\":\"message_stop\"}}\n",
    "{\"type\":\"result\",\"subtype\":\"success\",\"is_error\":false,\"total_cost_usd\":0.01}\n",
);

struct Idle;

/// Returns what Claude Code prints of a whole reply carrying `length` bytes of text: its start,
/// one piece of about 20 bytes per line, its end and its result.
#[must_use]
pub fn claude_code_reply(length: usize) -> Vec<u8> {
    let mut reply = REPLY_STARTS.as_bytes().to_vec();
    reply.extend(claude_code_output(length));
    reply.extend_from_slice(REPLY_ENDS.as_bytes());
    reply
}

/// Listens to `output` as Dot listens to Claude Code during a reply: a thread reads each line,
/// the listener decodes it and hands its events over; returns how many it handed over.
#[must_use]
pub fn listen_to_claude_code(output: &'static [u8]) -> usize {
    let (sender, receiver) = mpsc::sync_channel(QUEUED);
    let reader = thread::spawn(move || read_lines(Cursor::new(output), &sender));
    let mut toolbox = Idle;
    let cancellation = Cancellation::new();
    let hands = Hands {
        toolbox: &mut toolbox,
        permissions: &Idle,
        cancellation: &cancellation,
        compactor: &Idle,
        neighbours: None,
    };
    let mut ledger = Ledger::NOTHING_YET;
    let mut events = 0;
    let listened = Listener {
        session: &mut None,
        ledger: &mut ledger,
        in_context: &mut InContext::default(),
        stdin: &mut None,
        hands: &hands,
        on_event: &mut |_| events += 1,
    }
    .listen_after(Vec::new(), &receiver, &PromptId::fresh());
    drop(receiver);
    debug_assert!(listened.is_ok(), "the bench's reply is read whole");
    debug_assert!(
        reader.join().is_ok(),
        "the reader of the bench never panics"
    );
    events
}

impl Toolbox for Idle {
    fn folder(&self) -> Option<&Path> {
        None
    }

    fn inside(&self, _path: &str) -> Option<String> {
        None
    }

    fn run(
        &mut self,
        _call: &ToolCall,
        _tool_id: &str,
        _permissions: &dyn Permissions,
        _cancellation: &Cancellation,
        _on_output: &mut dyn FnMut(&[u8]),
    ) -> ToolOutput {
        ToolOutput::refused()
    }
}

impl Permissions for Idle {
    fn ask(&self, _permission: &Permission, _cancellation: &Cancellation) -> Decision {
        Decision::Deny
    }

    fn put_questions(&self, _questions: &Questions, _cancellation: &Cancellation) -> Answers {
        Answers::Closed
    }

    fn asks_first(&self) -> bool {
        true
    }
}

impl Compactor for Idle {
    fn compact(&self, _origin: Origin<'_>, _output: &str) -> Option<String> {
        None
    }

    fn readable<'a>(&self, output: &'a str) -> Cow<'a, str> {
        Cow::Borrowed(output)
    }

    fn tune(&mut self, _compaction: OutputCompaction) {}
}
