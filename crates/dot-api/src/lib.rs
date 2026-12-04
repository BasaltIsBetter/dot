//! Contracts and domain types shared by every Dot crate.

mod archive;
mod cancellation;
mod chat;
mod compaction;
mod connection;
mod file;
mod neighbours;
mod session;
mod settings;
mod text;
mod tool;

pub use crate::archive::{
    Archive, ArchiveError, Arrangement, Asked, Carried, Ending, Failure, Happened, ImageLabel,
    Journal, KeptId, KeptSession, Opening, PromptHistory, Record, Restored, Shelf, changed_lines,
};
pub use crate::cancellation::{CancelGuard, Cancellation};
pub use crate::chat::{
    AgentEvent, CatalogError, CatalogFailure, Chat, Image, ImageError, ImageFormat,
    LIVE_OUTPUT_LINES, LoadedSkill, Memory, Prompt, Recalled, Reply, ReplyError, ReplyEvent,
    ReplyFailure, Skill, SkillCatalog,
};
pub use crate::compaction::{
    CUT_OUTPUT_NOTE, Compactor, Origin, RAW_OUTPUT_MARK, WHOLE_OUTPUTS_FOLDER,
};
pub use crate::connection::{
    AccessToken, AccessTokenError, ApiKey, ApiKeyError, Cause, ConnectError, ConnectFailure,
    Connection, Connector, Credential, Secret,
};
pub use crate::file::{
    FileChange, Hunk, LARGEST_EDITED, Opened, PatchLine, Siblings, Stamp, Workspace, WorkspaceError,
};
pub use crate::neighbours::{AtWork, Briefing, Clash, Message, Neighbours, SendError, Sent};
pub use crate::session::{
    Cost, Instructions, Limits, Reading, Session, SessionStatus, Spending, Usage,
};
pub use crate::settings::{
    COMPACTION_VARIABLE, CaretBlink, Column, CutBounds, CutLevel, Effort, Hue, InterfaceSize,
    Language, Listing, Model, OutputCompaction, Preferences, PreferencesError, ReadingLine,
    SessionsColumn, Settings, Summaries, Toggle, Tuning, Volume,
};
pub use crate::text::{Text, Translator};
pub use crate::tool::{
    Action, Answer, AnsweredQuestion, Answers, Choice, Decision, Detail, Grant, LineRange,
    Permission, PermissionMode, Permissions, Policy, Question, Questions, SearchShow, TextSearch,
    ToolCall, ToolContent, ToolEnd, ToolKind, ToolOutput, ToolUse, Toolbox, USER_REFUSED_THE_TOOL,
    USER_STOPPED_THE_REPLY, Verdict, is_protected,
};

#[cfg(test)]
#[path = "../../../tests/memory_ceiling.rs"]
mod memory_ceiling;
