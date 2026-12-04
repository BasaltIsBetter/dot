mod language;
mod look;
mod outputs;
mod tuning;

use std::error::Error;
use std::fmt;

use crate::text::Text;
use crate::tool::PermissionMode;

pub use self::language::Language;
pub use self::look::{
    CaretBlink, Column, Hue, InterfaceSize, ReadingLine, SessionsColumn, Toggle, Volume,
};
pub use self::outputs::{COMPACTION_VARIABLE, CutBounds, CutLevel, OutputCompaction};
pub use self::tuning::{Effort, Listing, Model, Summaries, Tuning};

/// Everything the user chooses in Dot's settings: for every session of the window, but the
/// colour, the model and the effort, which are the session shown's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// How Claude answers, from the next prompt on: the [`model`](Tuning::model) and the
    /// [`effort`](Tuning::effort) of the session shown, kept for the first session at the next
    /// launch, each new session taking those of the session shown; the
    /// [`summaries`](Tuning::summaries), the [`compaction`](Tuning::compaction), and which
    /// [`skills`](Tuning::skills) and [`agents`](Tuning::agents) Claude is told of, of every
    /// session.
    pub tuning: Tuning,
    /// Whether Claude's actions are allowed at once or put to the user, from the next prompt on.
    pub permissions: PermissionMode,
    /// The colour of the session shown: what changes right now, its card, and the tools and the
    /// context gauge when their colours are on. Kept as the colour of the first session at the
    /// next launch; each new session takes one no other session has.
    pub color: Hue,
    /// `✓` in green, `✗` in red, and the context gauge in the session's
    /// [`color`](Self::color) while it grows and from 80 % on.
    pub state_colors: Toggle,
    /// The glyph of each tool in the session's [`color`](Self::color).
    pub tool_colors: Toggle,
    /// Language of every text Dot displays.
    pub language: Language,
    /// How large everything is drawn.
    pub size: InterfaceSize,
    /// Most characters on a line of the conversation.
    pub column: Column,
    /// Height of the band where the user writes.
    pub reading_line: ReadingLine,
    /// How the `_` behaves.
    pub caret: CaretBlink,
    /// When the column of session cards shows.
    pub sessions_column: SessionsColumn,
    /// Whether the status bar shows along the bottom of the window; off, it shows only while
    /// the settings are open, where their search is written.
    pub status_bar: Toggle,
    /// Whether each skill of the skills page wears a small drawing of its own, besides the
    /// colour of its family.
    pub skill_sprites: Toggle,
    /// Whether Dot makes its sounds: clicks for the user's hand, tones for Claude.
    pub sound: Toggle,
    /// How loud Dot's sounds are, while [`sound`](Self::sound) is on.
    pub volume: Volume,
}

/// The system refused to keep the settings, with its own words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreferencesError(pub String);

/// Where the user's [`Settings`] are kept between two launches of Dot.
pub trait Preferences: Send + Sync {
    /// Returns the settings kept, each one that is missing or cannot be read at its value in
    /// `defaults`.
    ///
    /// Reads the disk: call it at launch, before the window opens, or off the interface thread.
    fn load(&self, defaults: &Settings) -> Settings;

    /// Keeps `settings` for the next launch: only what differs from `defaults`, so that a
    /// setting left at its default follows Dot's default if it changes later.
    ///
    /// Writes the disk: call it off the interface thread.
    ///
    /// # Errors
    ///
    /// Returns a [`PreferencesError`] when the settings cannot be written.
    fn save(&self, settings: &Settings, defaults: &Settings) -> Result<(), PreferencesError>;

    /// Returns the folders whose own Claude Code settings the user always lets Claude Code
    /// start with ([`Action::TrustProject`](crate::Action::TrustProject)), as the system
    /// resolves them; none when nothing is kept or it cannot be read.
    ///
    /// Reads the disk: call it at launch, before the window opens, or off the interface thread.
    /// None for [`Preferences`] that leave this method alone.
    fn trusted_projects(&self) -> Vec<String> {
        Vec::new()
    }

    /// Keeps `folders` as the projects the user trusts, for the next launch, in place of those
    /// kept before.
    ///
    /// Writes the disk: call it off the interface thread. Keeps nothing for [`Preferences`]
    /// that leave this method alone.
    ///
    /// # Errors
    ///
    /// Returns a [`PreferencesError`] when the folders cannot be written.
    fn keep_trusted_projects(&self, _folders: &[String]) -> Result<(), PreferencesError> {
        Ok(())
    }

    /// Returns the names of the skills the user marked as favourites, in the order they were
    /// kept; none when nothing is kept or it cannot be read.
    ///
    /// Reads the disk: call it off the interface thread. None for [`Preferences`] that leave
    /// this method alone.
    fn favorite_skills(&self) -> Vec<String> {
        Vec::new()
    }

    /// Keeps `names` as the user's favourite skills for the next launch, in place of those kept
    /// before.
    ///
    /// Writes the disk: call it off the interface thread. Keeps nothing for [`Preferences`]
    /// that leave this method alone.
    ///
    /// # Errors
    ///
    /// Returns a [`PreferencesError`] when the favourites cannot be written.
    fn keep_favorite_skills(&self, _names: &[String]) -> Result<(), PreferencesError> {
        Ok(())
    }
}

impl PreferencesError {
    /// Returns what the interface tells the user.
    #[must_use]
    pub const fn text(&self) -> Text {
        Text::SettingsUnsaved
    }
}

impl fmt::Display for PreferencesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.text().id(), self.0)
    }
}

impl Error for PreferencesError {}

#[cfg(test)]
#[path = "../../../../tests/dot-api/settings/mod.rs"]
mod tests;
