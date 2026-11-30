use std::error::Error;
use std::fmt;

use crate::text::Text;

/// Largest file a person edits by hand in Dot, in bytes: 1 MiB.
pub const LARGEST_EDITED: u64 = 1_024 * 1_024;

/// What a file was like on the disk when it was read or written: its size, when it last changed
/// and which file it was on which disk. Two stamps that differ tell that the file changed, or was
/// replaced, in between.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    /// Size, in bytes.
    pub length: u64,
    /// When its content last changed, in nanoseconds on the system's clock.
    pub changed: i128,
    /// The disk it is on and its number there.
    pub identity: (u64, u64),
}

/// A file read for the person to change: its text, and its [`Stamp`] at that moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    /// The text, its Windows line ends turned into line breaks.
    pub text: String,
    /// What the file was like when it was read.
    pub stamp: Stamp,
}

/// The files a person reads and changes by hand in Dot: those of the session's folder, and those
/// Claude changed elsewhere.
///
/// A relative path is taken from the session's folder and refused when it leads out of it,
/// through `..` or a link; an absolute path names a file wherever it is. The interface only asks
/// for files of the folder and files Claude changed. Implementations touch the disk: call them
/// off the interface's thread.
pub trait Workspace: Send + Sync {
    /// Returns the text of the file at `path` and its [`Stamp`].
    ///
    /// # Errors
    ///
    /// Returns [`WorkspaceError`] when a relative path leads out of the folder, when the path
    /// names no regular file, when the file is larger than [`LARGEST_EDITED`] or is not UTF-8
    /// text, or when the system refuses to read it.
    fn read(&self, path: &str) -> Result<Opened, WorkspaceError>;

    /// Replaces the file at `path` with `text` in one step, keeping its permissions, and its
    /// Windows line ends when it had them, then returns its new [`Stamp`]: only while the file
    /// is still as `expected`, the stamp it had when it was read or last written, so that a
    /// change made on the disk since, by Claude or anyone else, is never written over.
    ///
    /// # Errors
    ///
    /// Returns [`WorkspaceError::Changed`] when the file is no longer as `expected`, or is gone;
    /// another [`WorkspaceError`] when a relative path leads out of the folder, when the path
    /// names no regular file, or when the system refuses to write it. The file is then left as
    /// it was.
    fn write(&self, path: &str, text: &str, expected: &Stamp) -> Result<Stamp, WorkspaceError>;

    /// Returns the entries of the folder at `path`, `""` for the session's folder itself:
    /// sorted by name whatever their case, folders ending with `/`, hidden ones left out.
    ///
    /// # Errors
    ///
    /// Returns [`WorkspaceError`] when a relative path leads out of the folder, or when the path
    /// names no folder the system lets Dot read.
    fn list(&self, path: &str) -> Result<Vec<String>, WorkspaceError>;
}

/// Why a file of the [`Workspace`] could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkspaceError {
    /// A relative path leads out of the session's folder, or the session has no folder.
    Outside,
    /// The path names a folder, a pipe, a socket or a device, not a file.
    NotAFile,
    /// The file is larger than [`LARGEST_EDITED`].
    TooLarge,
    /// The file is not UTF-8 text.
    NotText,
    /// The file changed on the disk, or is gone, since it was read or last written.
    Changed,
    /// The system refused, with its own words.
    Failed(String),
}

impl WorkspaceError {
    /// Returns what the interface tells the user.
    #[must_use]
    pub const fn text(&self) -> Text {
        match self {
            Self::Outside => Text::EditorOutside,
            Self::NotAFile => Text::EditorNotAFile,
            Self::TooLarge => Text::EditorTooLarge,
            Self::NotText => Text::EditorNotText,
            Self::Changed => Text::EditorChanged,
            Self::Failed(_) => Text::EditorFailed,
        }
    }
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Failed(cause) => write!(formatter, "{}: {cause}", self.text().id()),
            other => formatter.write_str(other.text().id()),
        }
    }
}

impl Error for WorkspaceError {}

#[cfg(test)]
#[path = "../../../../tests/dot-api/file/workspace.rs"]
mod tests;
