use std::borrow::Cow;

use crate::cancellation::Cancellation;
use crate::text::Text;
use crate::tool::asking::policy::is_protected;
use crate::tool::asking::question::{Answers, Questions};

const SCHEME_END: char = ':';
const WEB_SCHEMES: [&str; 2] = ["http", "https"];
const SLASHES: [char; 2] = ['/', '\\'];
const AUTHORITY_ENDS: [char; 4] = ['/', '\\', '?', '#'];
const LEFT_OUT: [char; 3] = ['\t', '\n', '\r'];
const LINE_ENDS: [char; 2] = ['\n', '\r'];
const USER_INFO_END: char = '@';
const PORT_START: char = ':';
const BRACKETED_HOST_END: char = ']';
const SPACE: char = ' ';
const LONGEST_INPUT_SHOWN: usize = 400;
const CUT: char = '…';

/// Something Claude wants to do that needs the user's yes first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Permission {
    /// Identifier of the tool call that asks, as in [`ReplyEvent::ToolStarted`](crate::ReplyEvent).
    pub tool_id: String,
    /// What the call would do.
    pub action: Action,
}

/// What a tool call would do, as the user is asked about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Run a shell command.
    Run {
        /// Command line.
        command: String,
    },
    /// Create or change a file inside the session's folder.
    Change {
        /// File to write.
        path: String,
    },
    /// Create or change a file outside the session's folder.
    ChangeOutside {
        /// File to write.
        path: String,
    },
    /// Read a file or list a folder outside the session's folder.
    ReadOutside {
        /// File or folder to read.
        path: String,
    },
    /// Fetch a web page.
    Fetch {
        /// Address of the page.
        url: String,
    },
    /// Search the web.
    SearchWeb {
        /// What to search for.
        query: String,
    },
    /// Use another tool.
    Use {
        /// Name of the tool.
        tool: String,
        /// Its input as Claude wrote it, in JSON, so that a "yes, always" covers this exact use
        /// only; empty for a tool every use of which one "yes, always" may cover.
        input: String,
    },
    /// Start Claude Code with the settings the project brings along: its own Claude Code
    /// settings, hooks, MCP servers, skills, agents and commands, which can run programs as soon
    /// as Claude Code starts. Never allowed by [`PermissionMode::Bypass`]; refused, Claude Code
    /// starts with the user's own settings only.
    TrustProject {
        /// The project's folder, as the system resolves it.
        folder: String,
        /// What the project brings along, one line per hook, server or file.
        shipped: String,
    },
}

/// The user's answer to a [`Permission`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Claude may go ahead.
    Allow,
    /// Claude may not; it reads that the user refused.
    Deny,
}

/// How Dot answers what Claude asks to do on the Mac, by either connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionMode {
    /// Puts each action that needs it to the user, then waits for their answer.
    Ask,
    /// Allows every action at once, without asking the user; a stopped reply still goes no
    /// further.
    Bypass,
}

/// What a "yes, always" answer covers until the window closes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Grant {
    /// This exact command line.
    Command(String),
    /// Every file created or changed inside the session's folder, except protected ones.
    Changes,
    /// This file inside the session's folder, protected because changing it can make code run
    /// later (see [`Policy`](crate::Policy)).
    ProtectedFile(String),
    /// This file, outside the session's folder, to change.
    ChangeOutside(String),
    /// This file or folder, outside the session's folder, to read.
    ReadOutside(String),
    /// Every page of this host.
    Host(String),
    /// Every web search.
    SearchWeb,
    /// This exact address, whose host cannot be told for sure.
    Page(String),
    /// Every use of this tool.
    Tool(String),
    /// This tool with this exact input.
    ToolInput {
        /// Name of the tool.
        tool: String,
        /// Its input, in JSON.
        input: String,
    },
    /// The settings this project's folder brings along, whatever they hold.
    Project(String),
}

/// Asks the user whether Claude may go ahead with what it wants to do.
pub trait Permissions {
    /// Asks the user about `permission` and blocks until they answer.
    ///
    /// Raising `cancellation` ends the wait at once with [`Decision::Deny`]: a stopped reply
    /// never goes ahead.
    fn ask(&self, permission: &Permission, cancellation: &Cancellation) -> Decision;

    /// Puts Claude's `questions` to the user and blocks until they answer them or close them.
    ///
    /// The user is asked whatever the [`PermissionMode`]: only they can answer. Raising
    /// `cancellation` ends the wait at once with [`Answers::Closed`].
    fn put_questions(&self, questions: &Questions, cancellation: &Cancellation) -> Answers;

    /// Returns whether actions are put to the user before they happen
    /// ([`PermissionMode::Ask`]). What cannot be put to them first, such as the web tools
    /// Anthropic runs on its own side, is then left out.
    fn asks_first(&self) -> bool;
}

impl Action {
    /// Returns what a "yes, always" answer to this action covers, or `None` for an action that
    /// can only be allowed once: a command over several lines, which the user may not have read
    /// whole.
    ///
    /// A command covers itself only; a change inside the folder covers every change inside it,
    /// except a protected file, which covers itself only; a page covers its host, or itself
    /// alone when its host cannot be told for sure; a tool given an input covers that input only.
    #[must_use]
    pub fn grant(&self) -> Option<Grant> {
        let grant = match self {
            Self::Run { command } if command.contains(LINE_ENDS) => return None,
            Self::Run { command } => Grant::Command(command.clone()),
            Self::Change { path } if is_protected(path) => Grant::ProtectedFile(path.clone()),
            Self::Change { .. } => Grant::Changes,
            Self::ChangeOutside { path } => Grant::ChangeOutside(path.clone()),
            Self::ReadOutside { path } => Grant::ReadOutside(path.clone()),
            Self::Fetch { url } => host(url).map_or_else(|| Grant::Page(url.clone()), Grant::Host),
            Self::SearchWeb { .. } => Grant::SearchWeb,
            Self::Use { tool, input } if input.is_empty() => Grant::Tool(tool.clone()),
            Self::Use { tool, input } => Grant::ToolInput {
                tool: tool.clone(),
                input: input.clone(),
            },
            Self::TrustProject { folder, .. } => Grant::Project(folder.clone()),
        };
        Some(grant)
    }

    /// Returns the text that asks the user, shown in front of what the action works on.
    #[must_use]
    pub const fn text(&self) -> Text {
        match self {
            Self::Run { .. } => Text::PermissionRun,
            Self::Change { .. } => Text::PermissionChange,
            Self::ChangeOutside { .. } => Text::PermissionChangeOutside,
            Self::ReadOutside { .. } => Text::PermissionReadOutside,
            Self::Fetch { .. } => Text::PermissionFetch,
            Self::SearchWeb { .. } => Text::PermissionSearchWeb,
            Self::Use { .. } => Text::PermissionUse,
            Self::TrustProject { .. } => Text::PermissionTrustProject,
        }
    }

    /// Returns what the action works on, as the user reads it: a tool given an input shows its
    /// name, then its input cut after 400 characters; a project, what it brings along.
    #[must_use]
    pub fn subject(&self) -> Cow<'_, str> {
        match self {
            Self::Run { command } => Cow::Borrowed(command),
            Self::Change { path } | Self::ChangeOutside { path } | Self::ReadOutside { path } => {
                Cow::Borrowed(path)
            }
            Self::Fetch { url } => Cow::Borrowed(url),
            Self::SearchWeb { query } => Cow::Borrowed(query),
            Self::Use { tool, input } if input.is_empty() => Cow::Borrowed(tool),
            Self::Use { tool, input } => Cow::Owned(format!("{tool} {}", shortened(input))),
            Self::TrustProject { shipped, .. } => Cow::Borrowed(shipped),
        }
    }
}

impl Grant {
    /// Returns the text that tells the user what "yes, always" covers.
    #[must_use]
    pub const fn text(&self) -> Text {
        match self {
            Self::Command(_) => Text::GrantCommand,
            Self::Changes => Text::GrantChanges,
            Self::ProtectedFile(_)
            | Self::ChangeOutside(_)
            | Self::ReadOutside(_)
            | Self::Page(_)
            | Self::ToolInput { .. } => Text::GrantFile,
            Self::Host(_) => Text::GrantHost,
            Self::SearchWeb => Text::GrantSearchWeb,
            Self::Tool(_) => Text::GrantTool,
            Self::Project(_) => Text::GrantProject,
        }
    }
}

fn host(url: &str) -> Option<String> {
    let url: String = url
        .trim_matches(|character: char| character.is_ascii_control() || character == SPACE)
        .chars()
        .filter(|character| !LEFT_OUT.contains(character))
        .collect();
    let after_scheme = match scheme_of(&url) {
        Some((scheme, rest)) if WEB_SCHEMES.contains(&scheme.to_ascii_lowercase().as_str()) => rest,
        Some(_) => return None,
        None => url.as_str(),
    };
    let authority = after_scheme
        .trim_start_matches(SLASHES)
        .split(AUTHORITY_ENDS)
        .next()
        .unwrap_or_default();
    let host_and_port = authority
        .rsplit_once(USER_INFO_END)
        .map_or(authority, |(_, host)| host);
    let host = match host_and_port.split_once(BRACKETED_HOST_END) {
        Some((bracketed, _)) => &host_and_port[..=bracketed.len()],
        None => host_and_port.split(PORT_START).next().unwrap_or_default(),
    };
    let host = host.to_ascii_lowercase();
    let known = !host.is_empty() && !WEB_SCHEMES.contains(&host.as_str());
    known.then_some(host)
}

fn scheme_of(url: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = url.split_once(SCHEME_END)?;
    let mut letters = scheme.chars();
    let is_a_scheme = letters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && letters.all(|letter| letter.is_ascii_alphanumeric() || "+-.".contains(letter));
    is_a_scheme.then_some((scheme, rest))
}

fn shortened(input: &str) -> Cow<'_, str> {
    match input.char_indices().nth(LONGEST_INPUT_SHOWN) {
        Some((cut, _)) => Cow::Owned(format!("{}{CUT}", &input[..cut])),
        None => Cow::Borrowed(input),
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-api/tool/asking/permission.rs"]
mod tests;
