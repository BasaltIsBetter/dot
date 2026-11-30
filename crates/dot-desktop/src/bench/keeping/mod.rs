use std::borrow::Cow;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use dot_api::{
    ArchiveError, Asked, Detail, Ending, FileChange, Happened, Journal, Memory, Opening, PatchLine,
    Recalled, Record, ReplyEvent, ToolEnd, ToolKind, ToolUse,
};

use crate::bench::IdTranslator;
use crate::conversation::Conversation;
use crate::reply::{Clock, Recorder};

const PIECES_PER_REPLY: usize = 20;
const PIECE: &str = "a few more words ";
const BETWEEN_PIECES: u64 = 120;
const EDIT: &str = "toolu_02";
const FILE_LINES: usize = 300;
const CHANGED_EVERY: usize = 3;
const PATCH_LINE_OVERHEAD: usize = 12;
const EXCHANGE_OVERHEAD: usize = 600;

/// What the thread of a reply keeps of each piece that streams in, before handing it on.
pub struct RecorderBench {
    recorder: Recorder<CountingJournal>,
    now: Instant,
    piece: ReplyEvent,
    tool: ReplyEvent,
}

/// A conversation kept in a journal, shown again as the window does when Dot starts.
pub struct ReplayBench {
    records: Vec<Record<'static>>,
}

struct CountingJournal {
    written: usize,
}

impl RecorderBench {
    /// Prepares a recorder whose journal only counts what it is handed.
    #[must_use]
    pub fn new() -> Self {
        Self {
            recorder: Recorder::new(CountingJournal { written: 0 }, Clock::default()),
            now: Instant::now(),
            piece: ReplyEvent::Text(PIECE.to_owned()),
            tool: ReplyEvent::ToolStarted {
                id: "toolu_01".to_owned(),
                tool: ToolUse {
                    kind: ToolKind::Run,
                    subject: "cargo test --workspace".to_owned(),
                },
            },
        }
    }

    /// Keeps a piece of text a millisecond after the one before, merged with it.
    pub fn piece(&mut self) {
        self.now += Duration::from_millis(1);
        self.recorder.heard(&self.piece, self.now);
    }

    /// Keeps a tool that starts, after the text before it.
    pub fn tool(&mut self) {
        self.now += Duration::from_millis(1);
        self.recorder.heard(&self.tool, self.now);
    }
}

impl Default for RecorderBench {
    fn default() -> Self {
        Self::new()
    }
}

impl ReplayBench {
    /// Prepares the journal of `exchanges` exchanges, each with its prompt, its text in
    /// merged pieces, a command and its end.
    #[must_use]
    pub fn of(exchanges: usize) -> Self {
        let mut records = Vec::new();
        let mut at = 0;
        for exchange in 0..exchanges {
            let mut add = |step: u64, happened: Happened<'static>| {
                at += step;
                records.push(Record {
                    at: Duration::from_millis(at),
                    happened,
                });
            };
            add(
                5_000,
                Happened::Asked(Asked {
                    text: Cow::Owned(format!("prompt number {exchange}, a sentence long")),
                    opening: Opening::Prompt,
                    images: Vec::new(),
                }),
            );
            for _ in 0..PIECES_PER_REPLY {
                add(BETWEEN_PIECES, heard(ReplyEvent::Text(PIECE.repeat(4))));
            }
            add(10, heard(started()));
            add(800, heard(ended()));
            add(10, Happened::Ended(Ending::default()));
        }
        Self { records }
    }

    /// Prepares a journal of about `bytes` bytes where each exchange changes a file of a few
    /// hundred lines, as a long session of edits leaves it.
    #[must_use]
    pub fn rich_in_changes(bytes: usize) -> Self {
        let mut before = String::new();
        let mut after = String::new();
        for line in 0..FILE_LINES {
            let same = format!("    let value_{line} = compute({line}, \"a string\");\n");
            before.push_str(&same);
            if line % CHANGED_EVERY == 0 {
                writeln!(
                    after,
                    "    let value_{line} = compute_again({line}, \"another\");"
                )
                .expect("a String takes any text");
            } else {
                after.push_str(&same);
            }
        }
        let change = FileChange::between("src/values.rs", &before, &after, false);
        let exchange_bytes = written_size(&change) + EXCHANGE_OVERHEAD;
        let mut records = Vec::new();
        let mut at = 0;
        let mut exchange = 0;
        while exchange * exchange_bytes < bytes {
            let mut add = |step: u64, happened: Happened<'static>| {
                at += step;
                records.push(Record {
                    at: Duration::from_millis(at),
                    happened,
                });
            };
            add(
                5_000,
                Happened::Asked(Asked {
                    text: Cow::Owned(format!("change the values, step {exchange}")),
                    opening: Opening::Prompt,
                    images: Vec::new(),
                }),
            );
            add(BETWEEN_PIECES, heard(ReplyEvent::Text(PIECE.repeat(4))));
            add(10, heard(edit_started()));
            add(
                10,
                heard(ReplyEvent::ToolChanged {
                    id: EDIT.to_owned(),
                    change: Box::new(change.clone()),
                }),
            );
            add(10, heard(edit_ended()));
            add(BETWEEN_PIECES, heard(ReplyEvent::Text(PIECE.repeat(4))));
            add(10, Happened::Ended(Ending::default()));
            exchange += 1;
        }
        Self { records }
    }

    /// Shows the conversation again and returns whether it holds exchanges.
    #[must_use]
    pub fn replay(&self) -> bool {
        let mut conversation = Conversation::default();
        conversation.replay(self.records.clone(), Instant::now(), &IdTranslator);
        conversation.has_exchanges()
    }

    /// Copies the records only, which [`ReplayBench::replay`] does first.
    #[must_use]
    pub fn copy(&self) -> usize {
        self.records.clone().len()
    }
}

impl Journal for CountingJournal {
    fn write(&mut self, record: &Record<'_>) -> Result<(), ArchiveError> {
        self.written += usize::from(matches!(record.happened, Happened::Heard(_)));
        Ok(())
    }

    fn flush(&mut self) -> Result<(), ArchiveError> {
        Ok(())
    }

    fn keep_memory(&mut self, _memory: &Memory<'_>) -> Result<(), ArchiveError> {
        Ok(())
    }

    fn recall_memory(&mut self) -> Option<Recalled> {
        None
    }
}

fn heard(event: ReplyEvent) -> Happened<'static> {
    Happened::Heard(Cow::Owned(event))
}

fn started() -> ReplyEvent {
    ReplyEvent::ToolStarted {
        id: "toolu_01".to_owned(),
        tool: ToolUse {
            kind: ToolKind::Run,
            subject: "cargo test".to_owned(),
        },
    }
}

fn written_size(change: &FileChange) -> usize {
    change
        .hunks
        .iter()
        .flat_map(|hunk| &hunk.lines)
        .map(|line| {
            let (PatchLine::Same(text) | PatchLine::Removed(text) | PatchLine::Added(text)) = line;
            text.len() + PATCH_LINE_OVERHEAD
        })
        .sum()
}

fn edit_started() -> ReplyEvent {
    ReplyEvent::ToolStarted {
        id: EDIT.to_owned(),
        tool: ToolUse {
            kind: ToolKind::Edit,
            subject: "src/values.rs".to_owned(),
        },
    }
}

fn edit_ended() -> ReplyEvent {
    ReplyEvent::ToolEnded {
        id: EDIT.to_owned(),
        end: ToolEnd::Done(Detail::Exit(0)),
    }
}

fn ended() -> ReplyEvent {
    ReplyEvent::ToolEnded {
        id: "toolu_01".to_owned(),
        end: ToolEnd::Done(Detail::Exit(0)),
    }
}
