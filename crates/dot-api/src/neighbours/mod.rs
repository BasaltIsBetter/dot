use std::path::Path;
use std::time::{Duration, Instant};

/// The other sessions of the window, as one session's Claude meets them: who changed which file,
/// what each one works on, and what they write to each other.
///
/// Each session holds its own; the binary hands every session of a window one from the same
/// registry. Files are named by their absolute path, links followed, so that two sessions name a
/// file the same way. `now` is the caller's clock.
pub trait Neighbours: Send + Sync {
    /// Records that this session's Claude read `file`, whole or in part.
    fn read(&self, file: &Path, now: Instant);

    /// Records that this session's Claude created or changed `file`.
    fn wrote(&self, file: &Path, now: Instant);

    /// Returns what writing `file` now would overwrite: the latest change another session made to
    /// it since this session last read or wrote it; `None` when there is none.
    fn clash(&self, file: &Path, now: Instant) -> Option<Clash>;

    /// Starts a reply of this session to `prompt`, in `folder` (links followed; `None` when the
    /// session has none), and returns what Claude should know first: the other sessions at work
    /// in the same project, and the messages left for this one, each handed over once. `None`
    /// when nothing is new since the previous reply.
    fn begin(&self, folder: Option<&Path>, prompt: &str, now: Instant) -> Option<Briefing>;

    /// Ends the reply [`Neighbours::begin`] started: the session no longer answers.
    fn end(&self, now: Instant);

    /// Forgets what this session's conversation was told about the others: once it starts
    /// afresh, the next [`Neighbours::begin`] tells everything again.
    fn reset(&self);

    /// Leaves `text` for the session the window shows as `to`, whose Claude reads it at the start
    /// of its next reply.
    ///
    /// # Errors
    ///
    /// Returns a [`SendError`] when no other session is open, when no session or more than one is
    /// shown as `to`, when `to` is this session, or when the text is empty or longer than
    /// [`Message::LONGEST`] characters. Nothing is left then.
    fn send(&self, to: &str, text: &str) -> Result<Sent, SendError>;
}

/// A change another session made to a file since this session last read or wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash {
    /// The name the window shows for the session that changed the file; `None` while it has none.
    pub by: Option<String>,
    /// How long ago it changed the file.
    pub ago: Duration,
}

/// What Claude should know, at the start of a reply, about the other sessions of the window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Briefing {
    /// The other sessions at work in the same project, in the order they opened.
    pub at_work: Vec<AtWork>,
    /// The messages left for this session, oldest first.
    pub messages: Vec<Message>,
}

/// Another session at work in the same project.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AtWork {
    /// The name the window shows for it; `None` while it has none.
    pub name: Option<String>,
    /// Whether its Claude is answering right now.
    pub answering: bool,
    /// The start of the last prompt it was sent, on one line.
    pub asked: Option<String>,
    /// The files it changed lately, latest first, relative to this session's folder.
    pub changed: Vec<String>,
    /// How many more files it changed lately than [`AtWork::changed`] lists.
    pub more: usize,
}

/// A message a session left for another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// The name the window showed for the session that wrote it; `None` while it had none.
    pub from: Option<String>,
    /// What its Claude wrote.
    pub text: String,
}

/// A message left: the session that will read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    /// The name the window shows for that session.
    pub to: String,
}

/// Why a message could not be left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendError {
    /// No other session is open in the window.
    Alone,
    /// No session is shown under this name.
    Unknown {
        /// The names of the other sessions, in the order they opened.
        names: Vec<String>,
    },
    /// More than one session is shown under this name.
    Ambiguous,
    /// The name is this session's own.
    ToItself,
    /// The text is empty, or only blanks.
    Empty,
    /// The text is longer than [`Message::LONGEST`] characters.
    TooLong,
}

impl Message {
    /// Most characters a message carries.
    pub const LONGEST: usize = 1_000;
}
