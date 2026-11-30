mod claim;
mod index;
mod journal;
mod shelf;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use dot_api::{Archive, ArchiveError, Arrangement, KeptId, Restored, Shelf};

use crate::private::{read_kept, set_aside, write_whole};

use self::claim::Claim;
use self::index::{INDEX, Kept};

pub use self::journal::FileJournal;

const LARGEST_INDEX: u64 = 1_024 * 1_024;
const UNREADABLE_INDEX: &str = "not an index Dot reads";

/// [`Archive`] of the sessions in a folder of Dot's own, `sessions` in Dot's folder of this
/// machine.
///
/// `index.json` lists the sessions of the window in order, each with its name, its colour and
/// its folder, and the session shown, then the sessions this launch closed. Each session keeps its
/// [`FileJournal`] in a folder named after its [`KeptId`]. Every file is readable by its owner
/// only, and every file but the journals is written whole beside the one it replaces, then put in
/// its place: never half written. A lock on a file of the folder, taken the first time it is
/// needed, keeps a second Dot from writing the same sessions: that Dot keeps none.
///
/// Only a session the index says was closed is ever forgotten: an index that cannot be read is
/// set aside as `index.json.unreadable`, and the sessions it listed stay on the disk, listed
/// nowhere, instead of being taken for closed ones.
#[derive(Debug)]
pub struct FileArchive {
    folder: Option<PathBuf>,
    claim: Arc<Claim>,
    arranging: Mutex<()>,
    known: Mutex<BTreeSet<KeptId>>,
}

impl FileArchive {
    /// Keeps the sessions in `folder`, created when something is first kept; without a folder,
    /// nothing is kept and every launch starts with a new session.
    #[must_use]
    pub fn new(folder: Option<PathBuf>) -> Self {
        Self {
            claim: Arc::new(Claim::new(folder.clone())),
            folder,
            arranging: Mutex::new(()),
            known: Mutex::new(BTreeSet::new()),
        }
    }

    fn kept(folder: &Path) -> Option<Kept> {
        let path = folder.join(INDEX);
        let unreadable = match read_kept(&path, LARGEST_INDEX) {
            Ok(None) => return None,
            Ok(Some(written)) => match index::read(&written) {
                Some(kept) => return Some(kept),
                None => UNREADABLE_INDEX.to_owned(),
            },
            Err(error) => error.to_string(),
        };
        tracing::warn!(
            cause = unreadable,
            "the index of the sessions cannot be read: it is set aside, and no session is forgotten"
        );
        if let Err(error) = set_aside(&path) {
            tracing::warn!(%error, "the unreadable index of the sessions could not be set aside");
        }
        None
    }

    fn know(&self, ids: impl IntoIterator<Item = KeptId>) {
        self.known
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(ids);
    }

    fn closed(&self, arrangement: &Arrangement) -> Vec<KeptId> {
        self.known
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .copied()
            .filter(|id| arrangement.sessions.iter().all(|session| session.id != *id))
            .collect()
    }
}

impl Archive for FileArchive {
    type Journal = FileJournal;

    fn restore(&self, alive: &[KeptId]) -> Shelf {
        let Some(folder) = &self.folder else {
            return Shelf::default();
        };
        if let Err(error) = self.claim.ours() {
            tracing::warn!(%error, "the sessions of this window will not be kept");
            return Shelf::default();
        }
        let Some(Kept {
            arrangement,
            forgotten,
        }) = Self::kept(folder)
        else {
            return Shelf::default();
        };

        for (id, error) in forget(folder, &forgotten, &arrangement, alive) {
            tracing::warn!(%error, %id, "a closed session could not be forgotten");
        }
        if let Some(sessions) = listed_nowhere(folder, &arrangement, alive) {
            tracing::info!(sessions, "sessions listed in no index are left on the disk");
        }
        self.know(arrangement.sessions.iter().map(|session| session.id));
        let sessions = arrangement
            .sessions
            .into_iter()
            .map(|session| {
                let kept = folder.join(session.id.to_string());
                Restored {
                    records: shelf::records_of(&kept),
                    session,
                }
            })
            .collect();
        Shelf {
            sessions,
            shown: arrangement.shown,
        }
    }

    fn journal(&self, id: KeptId) -> FileJournal {
        self.know([id]);
        let folder = self
            .folder
            .as_ref()
            .map(|folder| folder.join(id.to_string()));
        FileJournal::new(folder, Arc::clone(&self.claim))
    }

    fn arrange(&self, arrangement: &Arrangement) -> Result<(), ArchiveError> {
        let folder = self.folder.as_deref().ok_or_else(Claim::no_folder)?;
        self.claim.ours()?;
        let written = index::written(arrangement, &self.closed(arrangement))
            .map_err(|error| ArchiveError(error.to_string()))?;
        let _arranging = self
            .arranging
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        write_whole(folder, INDEX, |file| file.write_all(&written))?;
        Ok(())
    }
}

fn forget(
    folder: &Path,
    forgotten: &[KeptId],
    arrangement: &Arrangement,
    alive: &[KeptId],
) -> Vec<(KeptId, std::io::Error)> {
    let mut stuck = Vec::new();
    for &id in forgotten {
        if is_listed(id, arrangement) || alive.contains(&id) {
            continue;
        }
        match fs::remove_dir_all(folder.join(id.to_string())) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => stuck.push((id, error)),
            _ => {}
        }
    }
    stuck
}

fn listed_nowhere(folder: &Path, arrangement: &Arrangement, alive: &[KeptId]) -> Option<usize> {
    let nowhere = fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().to_str().and_then(KeptId::parse))
        .filter(|&id| !is_listed(id, arrangement) && !alive.contains(&id))
        .count();
    (nowhere > 0).then_some(nowhere)
}

fn is_listed(id: KeptId, arrangement: &Arrangement) -> bool {
    arrangement.sessions.iter().any(|session| session.id == id)
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/archive/mod.rs"]
pub(crate) mod tests;
