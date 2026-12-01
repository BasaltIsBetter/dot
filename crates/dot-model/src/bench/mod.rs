//! Hot paths of Claude's replies, opened to the benches of `benches/` only.
//!
//! Compiled with the `bench` feature, never in the app.

mod listen;

use std::io::{BufReader, Cursor};
use std::sync::mpsc;
use std::thread;

use std::path::{Path, PathBuf};
use std::time::Instant;

use dot_api::{
    Briefing, Cancellation, Clash, Effort, Model, Neighbours, ReplyEvent, SendError, Sent,
};

use crate::claude_code::{Incoming, QUEUED, parse, read_lines};
use crate::messages::{self, BenchTurn as Turn};
use crate::neighbours::Sightings;

pub use self::listen::{claude_code_reply, listen_to_claude_code};

struct Quiet;

const SYSTEM: &str = "You are Claude, working in a folder of the user's Mac.";

/// Returns an SSE stream of Claude's reply carrying `length` bytes of text, in pieces of about
/// 20 bytes, as Anthropic streams it.
#[must_use]
pub fn reply_stream(length: usize) -> Vec<u8> {
    let mut stream = String::from(concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"model\":\"claude-opus-5-5\",",
        "\"usage\":{\"input_tokens\":10,\"output_tokens\":1}}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,",
        "\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
    ));
    for _ in 0..length / 20 {
        stream.push_str(concat!(
            "event: content_block_delta\n",
            "data: {\"type\":\"content_block_delta\",\"index\":0,",
            "\"delta\":{\"type\":\"text_delta\",\"text\":\"a few words of text \"}}\n\n",
        ));
    }
    stream.push_str(concat!(
        "event: content_block_stop\n",
        "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},",
        "\"usage\":{\"output_tokens\":5}}\n\n",
        "event: message_stop\n",
        "data: {\"type\":\"message_stop\"}\n\n",
    ));
    stream.into_bytes()
}

/// Reads `stream` as Dot reads a reply and returns how many pieces it handed over.
#[must_use]
pub fn read_reply(stream: &[u8]) -> usize {
    let mut turn = Turn::replayable(None);
    let mut pieces = 0;
    let read = messages::read_stream(
        Cursor::new(stream),
        &mut turn,
        &mut |_| pieces += 1,
        &Cancellation::new(),
    );
    debug_assert!(read.is_ok(), "the bench stream is a whole reply");
    pieces
}

/// Prepares what is sent before a conversation of `history` bytes, as each turn does, and
/// returns how many bytes the request carries in all.
#[must_use]
pub fn prepare_request(history: &[u8]) -> usize {
    let head = messages::head(Model::OPUS_5_5.id, Effort::High, SYSTEM, (None, true));
    head.map_or(0, |head| head.len() + history.len())
}

/// Returns a conversation of about `length` bytes as the memory of the Messages API keeps it:
/// prompts and answers in turn, their texts full of commas, quotes and brackets.
#[must_use]
pub fn kept_conversation(length: usize) -> Vec<u8> {
    let text = "a \"quoted\" word, [a list], {a set}, and more words ".repeat(64);
    let mut history = Vec::with_capacity(length + text.len() * 2);
    let mut assistant = false;
    while history.len() < length {
        if !history.is_empty() {
            history.push(b',');
        }
        let message = if assistant {
            serde_json::json!({"role": "assistant", "content": [{"type": "text", "text": text}]})
        } else {
            serde_json::json!({"role": "user", "content": text})
        };
        if serde_json::to_writer(&mut history, &message).is_err() {
            break;
        }
        assistant = !assistant;
    }
    history
}

/// Takes `history` up as a conversation recalled at launch, and returns whether it was one.
#[must_use]
pub fn take_up(history: Vec<u8>) -> bool {
    let mut chat = messages::MessagesChat::new(Model::OPUS_5_5, Effort::High);
    chat.take_up(history);
    !chat.history().is_empty()
}

/// Returns what Claude Code prints of a reply carrying `length` bytes of text, one JSON line per
/// piece of about 20 bytes, as it streams it.
#[must_use]
pub fn claude_code_output(length: usize) -> Vec<u8> {
    let piece = concat!(
        "{\"type\":\"stream_event\",\"event\":{\"type\":\"content_block_delta\",",
        "\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"a few words of text \"}}}\n",
    );
    piece.repeat(length / 20).into_bytes()
}

/// Reads `output` as Dot reads Claude Code's: a thread reads each line and hands it over a
/// channel, the listener decodes it; returns how many lines were decoded.
#[must_use]
pub fn read_claude_code(output: &'static [u8]) -> usize {
    let (sender, receiver) = mpsc::sync_channel(QUEUED);
    let reader = thread::spawn(move || read_lines(Cursor::new(output), &sender));
    let decoded = receiver
        .iter()
        .take_while(|arrived| !matches!(arrived, Incoming::Ended(_)))
        .filter(|arrived| matches!(arrived, Incoming::Line(line) if parse(line).is_ok()))
        .count();
    debug_assert!(
        reader.join().is_ok(),
        "the reader of the bench never panics"
    );
    decoded
}

/// Reads `output` line by line on the calling thread, one buffer for every line: how Dot read
/// Claude Code's output before the live output of commands.
#[must_use]
pub fn read_claude_code_directly(output: &[u8]) -> usize {
    let mut reader = BufReader::new(output);
    let mut line = Vec::new();
    let mut decoded = 0;
    while let Ok(Some(read)) = dot_process::read_line(&mut reader, &mut line, usize::MAX) {
        if matches!(read, dot_process::Line::Whole) && parse(&line).is_ok() {
            decoded += 1;
        }
    }
    decoded
}

/// Hands `events` over as a reply does and returns how many arrived: through what watches the
/// files Claude reads and writes when `among_others`, straight otherwise. `folder` is the
/// session's.
#[must_use]
pub fn hand_over(events: &[ReplyEvent], among_others: bool, folder: Option<&Path>) -> usize {
    let quiet = Quiet;
    let mut sightings = among_others.then(|| Sightings::new(&quiet, folder.map(Path::to_path_buf)));
    let mut arrived = 0;
    for event in events {
        if let Some(sightings) = sightings.as_mut() {
            sightings.notice(event);
        }
        std::hint::black_box(event);
        arrived += 1;
    }
    arrived
}

impl Neighbours for Quiet {
    fn read(&self, _file: &Path, _now: Instant) {}

    fn wrote(&self, _file: &Path, _now: Instant) {}

    fn clash(&self, _file: &Path, _now: Instant) -> Option<Clash> {
        None
    }

    fn begin(&self, _folder: Option<&Path>, _prompt: &str, _now: Instant) -> Option<Briefing> {
        None
    }

    fn end(&self, _now: Instant) {}

    fn reset(&self) {}

    fn send(&self, to: &str, _text: &str) -> Result<Sent, SendError> {
        Ok(Sent { to: to.to_owned() })
    }
}

/// Returns the path of a file that exists, for the benches that follow what Claude reads.
#[must_use]
pub fn existing_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")
}
