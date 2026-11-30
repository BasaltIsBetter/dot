use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use dot_api::{ArchiveError, PromptHistory};
use serde::Serialize;
use serde_json::Value;

use crate::private::{read_kept, set_aside, write_shared};

const FILE_NAME: &str = "prompts.json";
const LARGEST_FILE: u64 = 4 * 1_024 * 1_024;
const PROMPTS_FORMAT: u64 = 1;
const FORMAT: &str = "format";
const PROMPTS: &str = "prompts";
const NO_FOLDER: &str = "Dot has no folder to keep the prompts in";
const NOT_PROMPTS: &str = "not prompts Dot reads";

/// [`PromptHistory`] kept in `prompts.json`, in Dot's own folder of this machine.
///
/// The file is written whole beside the one it replaces, under a name of the writing process,
/// then put in its place, readable by its owner only: two Dots that save at once each leave a
/// whole file, the last one's. A file that cannot be read, larger than 4 MiB or of another
/// format, is set aside as `prompts.json.unreadable` and read as no prompt at all, so that the
/// next save does not write over it.
#[derive(Debug)]
pub struct FilePromptHistory {
    folder: Option<PathBuf>,
    saving: Mutex<()>,
}

#[derive(Serialize)]
struct Written<'a> {
    format: u64,
    prompts: &'a [String],
}

impl FilePromptHistory {
    /// Keeps the prompts in `folder`, created when they are first saved; without a folder,
    /// nothing is kept.
    #[must_use]
    pub const fn new(folder: Option<PathBuf>) -> Self {
        Self {
            folder,
            saving: Mutex::new(()),
        }
    }
}

impl PromptHistory for FilePromptHistory {
    fn load(&self) -> Vec<String> {
        let Some(folder) = &self.folder else {
            return Vec::new();
        };
        let path = folder.join(FILE_NAME);
        let read = match read_kept(&path, LARGEST_FILE) {
            Ok(None) => return Vec::new(),
            Ok(Some(written)) => prompts_in(&written).ok_or_else(|| NOT_PROMPTS.to_owned()),
            Err(error) => Err(error.to_string()),
        };
        read.unwrap_or_else(|cause| {
            tracing::warn!(cause, "the prompts kept cannot be read: they are set aside");
            if let Err(error) = set_aside(&path) {
                tracing::warn!(%error, "the unreadable prompts could not be set aside");
            }
            Vec::new()
        })
    }

    fn save(&self, prompts: &[String]) -> Result<(), ArchiveError> {
        let folder = self
            .folder
            .as_deref()
            .ok_or_else(|| ArchiveError(NO_FOLDER.to_owned()))?;
        let written = serde_json::to_vec(&Written {
            format: PROMPTS_FORMAT,
            prompts,
        })
        .map_err(|error| ArchiveError(error.to_string()))?;
        let _saving = self.saving.lock().unwrap_or_else(PoisonError::into_inner);
        write_shared(folder, FILE_NAME, |file| file.write_all(&written))?;
        Ok(())
    }
}

fn prompts_in(written: &[u8]) -> Option<Vec<String>> {
    let kept = serde_json::from_slice::<Value>(written).ok()?;
    if kept.get(FORMAT).and_then(Value::as_u64) != Some(PROMPTS_FORMAT) {
        return None;
    }
    let prompts = kept.get(PROMPTS)?.as_array()?;
    Some(
        prompts
            .iter()
            .filter_map(Value::as_str)
            .filter(|prompt| !prompt.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/prompts/mod.rs"]
mod tests;
