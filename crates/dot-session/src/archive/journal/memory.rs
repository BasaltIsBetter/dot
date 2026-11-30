use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use dot_api::{Memory, Recalled};
use serde::{Deserialize, Serialize};

use crate::private::{open_ordinary, open_private_file, read_at_most, write_whole};

pub(crate) const MEMORY: &str = "memory";
pub(crate) const LARGEST_MEMORY: u64 = 40 * 1_024 * 1_024;
const HISTORY: &str = "history-";
const MEMORY_FORMAT: u64 = 2;
const NEW_LINE: u8 = b'\n';
const SHORTER_THAN_KEPT: &str = "the history is shorter than the one kept";

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pointer {
    memory: u64,
    history: u64,
    length: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Written {
    round: u64,
    history: u64,
    length: u64,
}

impl Written {
    fn grows_into(&self, memory: &Memory<'_>) -> bool {
        self.round == memory.round && self.length > 0 && length_of(memory.history) >= self.length
    }
}

pub(crate) fn keep(
    folder: &Path,
    memory: &Memory<'_>,
    before: Option<Written>,
) -> io::Result<Written> {
    let length = length_of(memory.history);
    if let Some(before) = before.filter(|before| before.grows_into(memory)) {
        add(folder, &before, memory.history)?;
        point(folder, before.history, length, &memory.state)?;
        return Ok(Written {
            round: memory.round,
            history: before.history,
            length,
        });
    }

    let history = next_history(folder);
    if length > 0 {
        write_whole(folder, &history_name(history), |file| {
            file.write_all(memory.history)
        })?;
    }
    point(folder, history, length, &memory.state)?;
    forget_other_histories(folder, history);
    Ok(Written {
        round: memory.round,
        history,
        length,
    })
}

pub(crate) fn recall(folder: &Path) -> Option<Recalled> {
    recall_within(folder, LARGEST_MEMORY)
}

fn recall_within(folder: &Path, largest: u64) -> Option<Recalled> {
    let mut kept = read_at_most(&folder.join(MEMORY), largest.saturating_add(1))?;
    if length_of(&kept) > largest {
        return None;
    }
    let end = kept.iter().position(|&byte| byte == NEW_LINE)?;
    let first = kept[..end].to_vec();
    kept.drain(..=end);

    let Ok(pointer) = serde_json::from_slice::<Pointer>(&first) else {
        return Some(Recalled {
            state: first,
            history: kept,
        });
    };
    if pointer.memory != MEMORY_FORMAT || pointer.length > largest {
        return None;
    }
    Some(Recalled {
        state: kept,
        history: history_of(folder, &pointer)?,
    })
}

fn add(folder: &Path, before: &Written, history: &[u8]) -> io::Result<()> {
    let added = usize::try_from(before.length)
        .ok()
        .and_then(|start| history.get(start..))
        .ok_or_else(|| io::Error::other(SHORTER_THAN_KEPT))?;
    if added.is_empty() {
        return Ok(());
    }
    let path = folder.join(history_name(before.history));
    let mut file = open_private_file(&path, OpenOptions::new().write(true))?;
    file.seek(SeekFrom::Start(before.length))?;
    file.write_all(added)?;
    file.set_len(length_of(history))?;
    file.sync_data()
}

fn point(folder: &Path, history: u64, length: u64, state: &[u8]) -> io::Result<()> {
    let pointer = Pointer {
        memory: MEMORY_FORMAT,
        history,
        length,
    };
    write_whole(folder, MEMORY, |file| {
        serde_json::to_writer(&mut *file, &pointer)?;
        file.write_all(&[NEW_LINE])?;
        file.write_all(state)
    })
}

fn history_of(folder: &Path, pointer: &Pointer) -> Option<Vec<u8>> {
    let length = usize::try_from(pointer.length).ok()?;
    if length == 0 {
        return Some(Vec::new());
    }
    let file = open_ordinary(&folder.join(history_name(pointer.history)))?;
    let mut history = Vec::with_capacity(length);
    file.take(pointer.length).read_to_end(&mut history).ok()?;
    (history.len() == length).then_some(history)
}

fn next_history(folder: &Path) -> u64 {
    histories_in(folder)
        .filter_map(|(number, _)| number)
        .max()
        .map_or(1, |last| last.saturating_add(1))
}

fn forget_other_histories(folder: &Path, kept: u64) {
    for (number, path) in histories_in(folder) {
        if number == Some(kept) {
            continue;
        }
        if let Err(error) = fs::remove_file(&path) {
            tracing::warn!(%error, file = %path.display(), "a history left behind could not be removed");
        }
    }
}

fn histories_in(folder: &Path) -> impl Iterator<Item = (Option<u64>, PathBuf)> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let rest = name.to_str()?.strip_prefix(HISTORY)?;
            let number = rest
                .bytes()
                .all(|byte| byte.is_ascii_digit())
                .then(|| rest.parse().ok())
                .flatten();
            Some((number, entry.path()))
        })
}

fn history_name(number: u64) -> String {
    format!("{HISTORY}{number}")
}

fn length_of(bytes: &[u8]) -> u64 {
    u64::try_from(bytes.len()).unwrap_or(u64::MAX)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-session/archive/journal/memory.rs"]
mod tests;
