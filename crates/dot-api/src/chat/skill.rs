use std::error::Error;
use std::fmt;

use crate::cancellation::Cancellation;
use crate::connection::{Cause, Credential};
use crate::text::Text;

/// A skill of the user's that Dot may tell Claude of or hide from it, as Claude Code lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skill {
    /// Its name, as typed after `/`: `rust-router`, or `figma:figma-use` for a plugin's.
    pub name: String,
    /// What it is for, in its author's words, on one line.
    pub description: String,
    /// Tokens its entry takes in the list of skills Claude reads with every request, as Claude
    /// Code counts them: what telling Claude of it costs per request.
    pub tokens: u64,
}

/// A skill the user loaded into a conversation, and whether Claude has it now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedSkill {
    /// Its name, as typed after `/`.
    pub name: String,
    /// Whether Claude has it in its context: false until the reply that loads it, and again
    /// once a summary of the conversation leaves it out, until the reply that loads it anew.
    pub in_context: bool,
}

/// Why the skills could not be listed, as told to the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogFailure {
    /// Dot reaches Claude through the Messages API, which has no skills: only Claude Code does.
    NotThroughClaudeCode,
    /// Claude Code is not installed, could not start, or did not say which skills it has.
    ClaudeCodeSilent,
    /// The listing was stopped before Claude Code answered.
    Stopped,
}

/// Error from a [`SkillCatalog`]: what failed, and the technical cause when there is one.
///
/// `Display` writes the identifier of the failure's [`Text`]; the cause, from Claude Code or the
/// system, is in English.
#[derive(Debug)]
pub struct CatalogError {
    failure: CatalogFailure,
    cause: Option<Cause>,
}

/// Where Dot learns which of the user's skills it may tell Claude of in a session's folder.
pub trait SkillCatalog: Send + Sync {
    /// Returns the skills Dot may tell Claude of or hide from it, in the folder of the session,
    /// in the order Claude Code gives them: neither those a plugin keeps listed nor those only
    /// the user may call.
    ///
    /// Blocks while Claude Code starts and answers, about a second, without reaching Anthropic:
    /// call it off the interface thread. `credential` says how Dot reaches Claude: only Claude
    /// Code has skills. Raising `cancellation` stops Claude Code and returns at once.
    ///
    /// # Errors
    ///
    /// Returns a [`CatalogError`] when Dot reaches Claude through the Messages API, when Claude
    /// Code cannot start or does not answer, and when `cancellation` is raised.
    fn skills(
        &self,
        credential: &Credential,
        cancellation: &Cancellation,
    ) -> Result<Vec<Skill>, CatalogError>;
}

impl CatalogFailure {
    /// Returns the text that explains the failure to the user.
    #[must_use]
    pub const fn text(self) -> Text {
        match self {
            Self::NotThroughClaudeCode => Text::SkillsOnlyThroughClaudeCode,
            Self::ClaudeCodeSilent => Text::SkillsClaudeCodeSilent,
            Self::Stopped => Text::SkillsStopped,
        }
    }
}

impl CatalogError {
    /// Creates an error without technical cause.
    #[must_use]
    pub const fn new(failure: CatalogFailure) -> Self {
        Self {
            failure,
            cause: None,
        }
    }

    /// Creates an error with the technical cause behind it.
    #[must_use]
    pub fn caused_by(failure: CatalogFailure, cause: impl Into<Cause>) -> Self {
        Self {
            failure,
            cause: Some(cause.into()),
        }
    }

    /// Returns what failed.
    #[must_use]
    pub const fn failure(&self) -> CatalogFailure {
        self.failure
    }
}

impl fmt::Display for CatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.failure.text().id())
    }
}

impl Error for CatalogError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_deref()
            .map(|cause| -> &(dyn Error + 'static) { cause })
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-api/chat/skill.rs"]
mod tests;
