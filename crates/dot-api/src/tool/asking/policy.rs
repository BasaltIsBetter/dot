use std::path::{Component, Path};

use crate::tool::asking::permission::{Action, Grant, PermissionMode};

const PROTECTED_FOLDERS: [&str; 5] = [".git", ".claude", ".cargo", ".vscode", ".husky"];
const PROTECTED_FILES: [&str; 8] = [
    ".envrc",
    ".mcp.json",
    ".pre-commit-config.yaml",
    "lefthook.yml",
    ".lefthook.yml",
    "lefthook-local.yml",
    "mise.toml",
    ".mise.toml",
];
const DOT: char = '.';

/// The one place that decides what Claude may do without asking, for one window.
///
/// Built from the [`PermissionMode`] of the user's settings, it gathers the "yes, always"
/// answers the user gives along the way. Changes to what makes code run later in the folder (git
/// hooks and settings, git hook managers, Claude Code and its MCP servers, Cargo, editor, direnv
/// and mise settings) are protected: a "yes, always" on the folder's changes does not cover
/// them, each asks for itself. Starting Claude Code with the
/// settings a project brings along ([`Action::TrustProject`]) is never allowed by
/// [`PermissionMode::Bypass`]: only a "yes, always" for that project covers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    mode: PermissionMode,
    grants: Vec<Grant>,
}

/// What a [`Policy`] says of an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Claude may go ahead without asking.
    Allow,
    /// The user must be asked first.
    Ask,
}

impl Policy {
    /// Creates the policy of a window, before the user has granted anything.
    #[must_use]
    pub const fn new(mode: PermissionMode) -> Self {
        Self {
            mode,
            grants: Vec::new(),
        }
    }

    /// Returns whether `action` may go ahead without asking the user.
    ///
    /// # Examples
    ///
    /// ```
    /// use dot_api::{Action, PermissionMode, Policy, Verdict};
    ///
    /// let mut policy = Policy::new(PermissionMode::Ask);
    /// let change = Action::Change { path: "src/main.rs".to_owned() };
    /// let hook = Action::Change { path: ".git/hooks/pre-commit".to_owned() };
    ///
    /// policy.grant_always(&change);
    /// assert_eq!(policy.judge(&change), Verdict::Allow);
    /// assert_eq!(policy.judge(&hook), Verdict::Ask);
    /// ```
    #[must_use]
    pub fn judge(&self, action: &Action) -> Verdict {
        let granted = |grant: Grant| self.grants.contains(&grant);
        if action.grant().is_some_and(granted) {
            return Verdict::Allow;
        }
        let bypassed = self.mode == PermissionMode::Bypass;
        if bypassed && !matches!(action, Action::TrustProject { .. }) {
            return Verdict::Allow;
        }
        Verdict::Ask
    }

    /// Judges the next actions by `mode`, chosen again in the settings. The "yes, always"
    /// answers given so far are kept.
    pub const fn switch_to(&mut self, mode: PermissionMode) {
        self.mode = mode;
    }

    /// Returns whether actions are put to the user first: [`PermissionMode::Ask`].
    #[must_use]
    pub const fn asks_first(&self) -> bool {
        matches!(self.mode, PermissionMode::Ask)
    }

    /// Lets every action covered like `action` go ahead without asking, until the window closes.
    ///
    /// An action that can only be allowed once, such as a command over several lines (see
    /// [`Action::grant`]), grants nothing: the next one asks again.
    pub fn grant_always(&mut self, action: &Action) {
        let Some(grant) = action.grant() else {
            return;
        };
        if !self.grants.contains(&grant) {
            self.grants.push(grant);
        }
    }
}

/// Returns whether changing `path`, inside the session's folder, can make code run later:
/// anything in a `.git`, `.claude`, `.cargo`, `.vscode` or `.husky` folder, or a `.envrc`,
/// `.mcp.json`, `.pre-commit-config.yaml`, `lefthook.yml`, `.lefthook.yml`, `lefthook-local.yml`,
/// `mise.toml` or `.mise.toml` file, whatever the case of their names: the disks of macOS do not
/// tell `.GIT` from `.git`, nor `.vſcode` (long s) from `.vscode`.
///
/// Names are compared as the disk would: invisible characters left out, letters folded by
/// Unicode case. Any other name that starts with a dot and holds a character beyond ASCII is
/// protected too, since a disk may read it as one of these.
#[must_use]
pub fn is_protected(path: &str) -> bool {
    let path = Path::new(path);
    let in_protected_folder = path.components().any(|component| match component {
        Component::Normal(name) => name
            .to_str()
            .is_none_or(|name| is_protected_name(name, &PROTECTED_FOLDERS)),
        _ => false,
    });
    let protected_file = path.file_name().is_some_and(|name| {
        name.to_str()
            .is_none_or(|name| is_protected_name(name, &PROTECTED_FILES))
    });
    in_protected_folder || protected_file
}

fn is_protected_name(name: &str, protected: &[&str]) -> bool {
    let visible: String = name
        .chars()
        .filter(|&letter| !is_invisible(letter))
        .collect();
    if visible.starts_with(DOT) && !name.is_ascii() {
        return true;
    }
    let folded: String = visible
        .chars()
        .flat_map(char::to_uppercase)
        .flat_map(char::to_lowercase)
        .collect();
    protected.contains(&folded.as_str())
}

const fn is_invisible(letter: char) -> bool {
    matches!(
        letter,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
    )
}

#[cfg(test)]
#[path = "../../../../../tests/dot-api/tool/asking/policy.rs"]
mod tests;
