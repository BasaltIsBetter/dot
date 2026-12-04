use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::lines::{joined, server_lines, settings_lines};

const SETTINGS_FILES: [&str; 2] = [".claude/settings.json", ".claude/settings.local.json"];
const SERVERS_FILE: &str = ".mcp.json";
const FOLDERS: [&str; 3] = [".claude/skills", ".claude/agents", ".claude/commands"];
const PARENT: &str = "../";
const COUNTED: &str = " ×";
const LARGEST_FILE: usize = 1_024 * 1_024;
const MOST_COUNTED: usize = 9_999;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shipped {
    pub(crate) folder: String,
    pub(crate) lines: String,
    pub(crate) fingerprint: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Unreadable(pub(crate) PathBuf);

pub(crate) fn shipped(folder: &Path, home: Option<&Path>) -> Result<Option<Shipped>, Unreadable> {
    let folder = fs::canonicalize(folder).map_err(|_| Unreadable(folder.to_path_buf()))?;
    let home = home.and_then(|home| fs::canonicalize(home).ok());
    let mut hasher = DefaultHasher::new();
    let mut lines = Vec::new();
    for (depth, place) in folder.ancestors().enumerate() {
        if home.as_deref() == Some(place) {
            break;
        }
        let shown = PARENT.repeat(depth);
        look_in(place, &shown, &mut lines, &mut hasher)?;
    }
    if lines.is_empty() {
        return Ok(None);
    }
    lines.hash(&mut hasher);
    Ok(Some(Shipped {
        folder: folder.to_string_lossy().into_owned(),
        lines: joined(&lines),
        fingerprint: hasher.finish(),
    }))
}

fn look_in(
    place: &Path,
    shown: &str,
    lines: &mut Vec<String>,
    hasher: &mut DefaultHasher,
) -> Result<(), Unreadable> {
    for name in SETTINGS_FILES {
        if let Some(written) = found(&place.join(name), hasher)? {
            settings_lines(&format!("{shown}{name}"), &written, lines);
        }
    }
    if let Some(written) = found(&place.join(SERVERS_FILE), hasher)? {
        server_lines(&format!("{shown}{SERVERS_FILE}"), &written, lines);
    }
    for name in FOLDERS {
        if let Some(count) = entries(&place.join(name)) {
            count.hash(hasher);
            lines.push(format!("{shown}{name}/{COUNTED}{count}"));
        }
    }
    Ok(())
}

fn found(path: &Path, hasher: &mut DefaultHasher) -> Result<Option<Value>, Unreadable> {
    if fs::symlink_metadata(path).is_err() {
        return Ok(None);
    }
    path.hash(hasher);
    let unreadable = || Unreadable(path.to_path_buf());
    let written = read(path).ok_or_else(unreadable)?;
    written.hash(hasher);
    serde_json::from_slice(&written)
        .map(Some)
        .map_err(|_| unreadable())
}

fn read(path: &Path) -> Option<Vec<u8>> {
    let (opened, metadata) = dot_process::open_without_waiting(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let mut written = Vec::new();
    let most = u64::try_from(LARGEST_FILE + 1).ok()?;
    opened.take(most).read_to_end(&mut written).ok()?;
    (written.len() <= LARGEST_FILE).then_some(written)
}

fn entries(folder: &Path) -> Option<usize> {
    let listed = fs::read_dir(folder).ok()?;
    Some(listed.take(MOST_COUNTED).count())
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/project/shipped.rs"]
mod tests;
