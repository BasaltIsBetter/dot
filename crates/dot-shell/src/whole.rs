use std::ffi::OsString;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dot_api::WHOLE_OUTPUTS_FOLDER;

const KEPT_FOR: Duration = Duration::from_hours(24);
const SECONDS_IN_A_DAY: u64 = 24 * 60 * 60;
const FOLDER_OF_ITS_OWNER: u32 = 0o700;
const FILE_OF_ITS_OWNER: u32 = 0o600;
const OPEN_TO_OTHERS: u32 = 0o077;
const CACHE_IN_THE_HOME_FOLDER: &str = ".cache";
const BYTES_IN_A_MEBIBYTE: usize = 1_024 * 1_024;
const BYTES_IN_A_MEBIBYTE_OF_A_FOLDER: u64 = 1_024 * 1_024;
const THE_FOLDER_OF_WHOLE_OUTPUTS_IS_OPEN_TO_OTHER_USERS: &str =
    "the folder of whole outputs is open to other users";
const THE_FOLDER_OF_WHOLE_OUTPUTS_BELONGS_TO_ANOTHER_USER: &str =
    "the folder of whole outputs belongs to another user";

/// Most mebibytes kept of one output: what comes after is not kept.
pub const MOST_MEBIBYTES_KEPT: usize = 64;

/// Most mebibytes kept of all outputs together: the oldest are forgotten first.
pub const MOST_MEBIBYTES_IN_ALL: u64 = 512;

/// Where the outputs that were cut are kept whole, for a day.
///
/// Each one is a file only its owner can read, in a folder that is its owner's and that only
/// its owner can open: an output may hold what a command printed of a secret. No more than
/// [`MOST_MEBIBYTES_KEPT`] mebibytes are kept of an output, and no more than
/// [`MOST_MEBIBYTES_IN_ALL`] of all of them: once a new one is started, the oldest are
/// forgotten until it fits. When the folder is refused, the file goes to the first fallback
/// folder that is not, under the same checks. Nothing in a folder is forgotten before the
/// folder is known to be the user's own.
pub struct WholeOutputs {
    folder: PathBuf,
    fallbacks: Vec<PathBuf>,
    name: String,
    now: SystemTime,
    pub(crate) most_kept: usize,
    pub(crate) most_in_all: u64,
}

impl WholeOutputs {
    /// Creates the keeper of the output of one command, run now by the process `process`: its
    /// file in `folder` is named after the second of the day and the process, so that two
    /// commands of the same day never share one, in as few characters as that takes.
    #[must_use]
    pub fn new(folder: PathBuf, now: SystemTime, process: u32) -> Self {
        let second_of_the_day = now
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs() % SECONDS_IN_A_DAY);
        Self {
            folder,
            fallbacks: Vec::new(),
            name: format!("{second_of_the_day}-{process}"),
            now,
            most_kept: MOST_MEBIBYTES_KEPT * BYTES_IN_A_MEBIBYTE,
            most_in_all: MOST_MEBIBYTES_IN_ALL * BYTES_IN_A_MEBIBYTE_OF_A_FOLDER,
        }
    }

    /// Returns the same keeper, which keeps an output in `fallback` when its own folder, and
    /// every fallback given before this one, is refused: another user made it, it is open to
    /// others, or it cannot be made.
    #[must_use]
    pub fn or_else_in(mut self, fallback: PathBuf) -> Self {
        self.fallbacks.push(fallback);
        self
    }

    /// Writes `output` to its file and returns the path, after forgetting the outputs kept for
    /// more than a day.
    ///
    /// # Errors
    ///
    /// Returns an error if, in the folder and then in each fallback, the folder cannot be
    /// created, is open to other users or belongs to one, or the file already exists; or if the
    /// file cannot be written.
    pub fn keep(&self, output: &[u8]) -> io::Result<PathBuf> {
        let mut kept = self.start()?;
        kept.write(output)?;
        Ok(kept.path)
    }

    /// Creates the file, empty, for an output that is kept as it comes, after forgetting the
    /// outputs kept for more than a day.
    ///
    /// # Errors
    ///
    /// Returns an error if, in the folder and then in each fallback, the folder cannot be
    /// created, is open to other users or belongs to one, or the file already exists.
    pub fn start(&self) -> io::Result<Kept> {
        let mut started = self.start_in(&self.folder);
        for fallback in &self.fallbacks {
            if started.is_ok() {
                break;
            }
            started = self.start_in(fallback);
        }
        started
    }

    fn start_in(&self, folder_path: &Path) -> io::Result<Kept> {
        DirBuilder::new()
            .recursive(true)
            .mode(FOLDER_OF_ITS_OWNER)
            .create(folder_path)?;
        let folder = fs::symlink_metadata(folder_path)?;
        if !folder.is_dir() || folder.mode() & OPEN_TO_OTHERS != 0 {
            return Err(refused(THE_FOLDER_OF_WHOLE_OUTPUTS_IS_OPEN_TO_OTHER_USERS));
        }

        let path = folder_path.join(&self.name);
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(FILE_OF_ITS_OWNER)
            .open(&path)?;
        if let Err(refusal) = of_one_owner(folder.uid(), file.metadata()?.uid()) {
            fs::remove_file(&path)?;
            return Err(refusal);
        }
        self.forget_the_old(folder_path, &path);
        Ok(Kept {
            file,
            path,
            room: self.most_kept,
            is_whole: true,
        })
    }

    fn forget_the_old(&self, folder: &Path, started: &Path) {
        let Ok(kept) = fs::read_dir(folder) else {
            return;
        };
        let mut young = Vec::new();
        for file in kept.flatten().filter(|file| file.path() != started) {
            let Ok(metadata) = file.metadata() else {
                continue;
            };
            let Ok(written) = metadata.modified() else {
                continue;
            };
            let is_old = self
                .now
                .duration_since(written)
                .is_ok_and(|age| age > KEPT_FOR);
            if is_old {
                fs::remove_file(file.path()).unwrap_or_default();
            } else {
                young.push((written, metadata.len(), file.path()));
            }
        }
        self.forget_the_oldest_past_the_ceiling(young);
    }

    fn forget_the_oldest_past_the_ceiling(&self, mut young: Vec<(SystemTime, u64, PathBuf)>) {
        let room_for_this_one = u64::try_from(self.most_kept).unwrap_or(u64::MAX);
        let mut total = young.iter().fold(room_for_this_one, |total, (_, size, _)| {
            total.saturating_add(*size)
        });
        young.sort_unstable_by_key(|(written, _, _)| *written);
        for (_, size, path) in young {
            if total <= self.most_in_all {
                return;
            }
            fs::remove_file(path).unwrap_or_default();
            total -= size;
        }
    }
}

/// Returns where outputs are kept whole inside the user's own temporary folder, `named` by the
/// environment: `None` when it is not named, or not by an absolute path.
#[must_use]
pub fn in_own_temporary_folder(named: Option<OsString>) -> Option<PathBuf> {
    named
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(WHOLE_OUTPUTS_FOLDER))
}

/// Returns where outputs are kept whole inside the user's own cache folder: the one `cache`
/// names (`XDG_CACHE_HOME`), or else `.cache` in the `home` folder. `None` when neither is
/// named by an absolute path.
#[must_use]
pub fn in_own_cache_folder(cache: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let absolute = |named: Option<OsString>| {
        named
            .map(PathBuf::from)
            .filter(|folder| folder.is_absolute())
    };
    absolute(cache)
        .or_else(|| absolute(home).map(|home| home.join(CACHE_IN_THE_HOME_FOLDER)))
        .map(|folder| folder.join(WHOLE_OUTPUTS_FOLDER))
}

fn of_one_owner(folder_owner: u32, file_owner: u32) -> io::Result<()> {
    if folder_owner == file_owner {
        return Ok(());
    }
    Err(refused(THE_FOLDER_OF_WHOLE_OUTPUTS_BELONGS_TO_ANOTHER_USER))
}

fn refused(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, reason)
}

/// The file of an output that is being kept whole.
pub struct Kept {
    pub(crate) file: File,
    pub(crate) path: PathBuf,
    pub(crate) room: usize,
    pub(crate) is_whole: bool,
}

impl Kept {
    /// Writes the next `piece` of the output at the end of the file, as far as the file may
    /// still grow.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be written.
    pub fn write(&mut self, piece: &[u8]) -> io::Result<()> {
        let fitting = &piece[..piece.len().min(self.room)];
        self.room -= fitting.len();
        self.is_whole &= fitting.len() == piece.len();
        self.file.write_all(fitting)
    }

    /// Returns whether the file holds all of the output so far: `false` once the output went
    /// past what is kept of one.
    #[must_use]
    pub const fn is_whole(&self) -> bool {
        self.is_whole
    }

    /// Returns where the output is kept.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Removes the file of an output nobody needs whole.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be removed.
    pub fn forget(self) -> io::Result<()> {
        fs::remove_file(self.path)
    }
}

#[cfg(test)]
#[path = "../../../tests/dot-shell/whole.rs"]
mod tests;
