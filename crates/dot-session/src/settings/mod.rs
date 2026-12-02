mod favorites;
mod listed;
mod stored;
mod trusted;

use std::path::PathBuf;

use dot_api::{Preferences, PreferencesError, Settings};

use crate::private::{read_kept, write_shared};

pub(crate) use self::stored::{hue_name, hue_named};

const FILE_NAME: &str = "settings.json";
const LARGEST_FILE: u64 = 64 * 1_024;
const TRUSTED_FILE_NAME: &str = "trusted.json";
const LARGEST_TRUSTED_FILE: u64 = 5 * 1_024 * 1_024;
const SKILLS_FILE_NAME: &str = "skills.json";
const LARGEST_SKILLS_FILE: u64 = 512 * 1_024;
const NO_FOLDER: &str = "Dot has no folder to keep its settings in";

/// [`Preferences`] kept in `settings.json`, in Dot's own folder of this Mac.
///
/// The file holds only the settings that differ from Dot's defaults, as JSON. A setting that is
/// missing, unknown or unreadable falls back to its default, the others are kept: a damaged
/// file never costs more than the settings it damaged. One exception, so that damage never
/// lets Claude act unasked: a file that is there but cannot be read at all, or whose actions
/// setting is unknown, makes Claude ask before it acts
/// ([`PermissionMode::Ask`](dot_api::PermissionMode::Ask)).
///
/// The projects the user trusts are kept beside it, in `trusted.json`: 1,024 folders at most,
/// each once, absolute, of 4,096 bytes at most and without control characters; a damaged file
/// trusts none.
///
/// The user's favourite skills are kept beside it, in `skills.json`: 1,024 names at most, each
/// once, of 256 bytes at most and without control characters; a damaged file keeps none.
///
/// Each file is written whole under a name of the writing process, then put in place: two Dots
/// that save at once each leave a whole file, the last one's.
#[derive(Clone, Debug)]
pub struct FilePreferences {
    folder: Option<PathBuf>,
}

impl FilePreferences {
    /// Keeps the settings in `folder`, created when they are first saved; without a folder,
    /// nothing is kept and every launch starts from the defaults.
    #[must_use]
    pub const fn new(folder: Option<PathBuf>) -> Self {
        Self { folder }
    }
}

impl Preferences for FilePreferences {
    fn load(&self, defaults: &Settings) -> Settings {
        let Some(folder) = &self.folder else {
            return *defaults;
        };
        match read_kept(&folder.join(FILE_NAME), LARGEST_FILE) {
            Ok(None) => *defaults,
            Ok(Some(written)) => stored::read(&written, defaults),
            Err(error) => {
                tracing::warn!(%error, "the settings cannot be read: Claude asks before it acts");
                stored::cautious(defaults)
            }
        }
    }

    fn save(&self, settings: &Settings, defaults: &Settings) -> Result<(), PreferencesError> {
        let folder = self
            .folder
            .as_ref()
            .ok_or_else(|| PreferencesError(NO_FOLDER.to_owned()))?;
        write_shared(folder, FILE_NAME, |file| {
            file.write_all(&stored::written(settings, defaults))
        })
        .map_err(|error| PreferencesError(error.to_string()))
    }

    fn trusted_projects(&self) -> Vec<String> {
        let Some(folder) = &self.folder else {
            return Vec::new();
        };
        match read_kept(&folder.join(TRUSTED_FILE_NAME), LARGEST_TRUSTED_FILE) {
            Ok(None) => Vec::new(),
            Ok(Some(written)) => trusted::read(&written),
            Err(error) => {
                tracing::warn!(%error, "the trusted projects cannot be read: none is trusted");
                Vec::new()
            }
        }
    }

    fn keep_trusted_projects(&self, folders: &[String]) -> Result<(), PreferencesError> {
        let folder = self
            .folder
            .as_ref()
            .ok_or_else(|| PreferencesError(NO_FOLDER.to_owned()))?;
        write_shared(folder, TRUSTED_FILE_NAME, |file| {
            file.write_all(&trusted::written(folders))
        })
        .map_err(|error| PreferencesError(error.to_string()))
    }

    fn favorite_skills(&self) -> Vec<String> {
        let Some(folder) = &self.folder else {
            return Vec::new();
        };
        match read_kept(&folder.join(SKILLS_FILE_NAME), LARGEST_SKILLS_FILE) {
            Ok(None) => Vec::new(),
            Ok(Some(written)) => favorites::read(&written),
            Err(error) => {
                tracing::warn!(%error, "the favourite skills cannot be read: none is kept");
                Vec::new()
            }
        }
    }

    fn keep_favorite_skills(&self, names: &[String]) -> Result<(), PreferencesError> {
        let folder = self
            .folder
            .as_ref()
            .ok_or_else(|| PreferencesError(NO_FOLDER.to_owned()))?;
        write_shared(folder, SKILLS_FILE_NAME, |file| {
            file.write_all(&favorites::written(names))
        })
        .map_err(|error| PreferencesError(error.to_string()))
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/settings/mod.rs"]
mod tests;
