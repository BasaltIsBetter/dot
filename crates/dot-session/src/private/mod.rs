use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, BufWriter, ErrorKind, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;
use std::time::{Duration, SystemTime};

use dot_process::open_without_waiting;

pub(crate) const PRIVATE_FILE: u32 = 0o600;
pub(crate) const PRIVATE_FOLDER: u32 = 0o700;
pub(crate) const BEING_WRITTEN: &str = ".new";
pub(crate) const SET_ASIDE: &str = ".unreadable";
pub(crate) const STALE_WRITE: Duration = Duration::from_hours(1);
const NOT_AN_ORDINARY_FILE: &str = "not an ordinary file";
const LARGER_THAN_ITS_BOUND: &str = "larger than Dot reads";

pub(crate) fn read_at_most(path: &Path, largest: u64) -> Option<Vec<u8>> {
    let file = open_ordinary(path)?;
    let mut read = Vec::new();
    file.take(largest).read_to_end(&mut read).ok()?;
    Some(read)
}

pub(crate) fn read_kept(path: &Path, largest: u64) -> io::Result<Option<Vec<u8>>> {
    let (file, metadata) = match open_without_waiting(path) {
        Ok(opened) => opened,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() {
        return Err(io::Error::other(NOT_AN_ORDINARY_FILE));
    }
    let mut read = Vec::new();
    file.take(largest.saturating_add(1))
        .read_to_end(&mut read)?;
    if u64::try_from(read.len()).map_or(true, |length| length > largest) {
        return Err(io::Error::other(LARGER_THAN_ITS_BOUND));
    }
    Ok(Some(read))
}

pub(crate) fn set_aside(path: &Path) -> io::Result<()> {
    let mut aside = path.as_os_str().to_owned();
    aside.push(SET_ASIDE);
    fs::rename(path, aside)
}

pub(crate) fn open_ordinary(path: &Path) -> Option<File> {
    let (file, metadata) = open_without_waiting(path).ok()?;
    metadata.is_file().then_some(file)
}

pub(crate) fn create_private_folder(folder: &Path) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(PRIVATE_FOLDER)
        .create(folder)
}

pub(crate) fn open_private_file(path: &Path, options: &mut OpenOptions) -> io::Result<File> {
    options.mode(PRIVATE_FILE).open(path)
}

pub(crate) fn write_whole(
    folder: &Path,
    name: &str,
    write: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> io::Result<()> {
    write_beside(folder, name, &format!("{name}{BEING_WRITTEN}"), write)
}

pub(crate) fn write_shared(
    folder: &Path,
    name: &str,
    write: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> io::Result<()> {
    let ours = being_written_by(name, std::process::id());
    forget_stale_writes(folder, name, &ours, SystemTime::now());
    write_beside(folder, name, &ours, write)
}

pub(crate) fn being_written_by(name: &str, process: u32) -> String {
    format!("{name}.{process}{BEING_WRITTEN}")
}

pub(crate) fn forget_stale_writes(folder: &Path, name: &str, ours: &str, now: SystemTime) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            continue;
        };
        if file_name == ours || !is_a_write_of(file_name, name) {
            continue;
        }
        let stale = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|modified| {
                now.duration_since(modified)
                    .is_ok_and(|age| age >= STALE_WRITE)
            });
        if stale && let Err(error) = fs::remove_file(entry.path()) {
            tracing::warn!(%error, file = file_name, "a write left behind could not be removed");
        }
    }
}

fn is_a_write_of(file_name: &str, name: &str) -> bool {
    file_name
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix('.'))
        .and_then(|rest| rest.strip_suffix(BEING_WRITTEN))
        .is_some_and(|process| {
            !process.is_empty() && process.bytes().all(|byte| byte.is_ascii_digit())
        })
}

fn write_beside(
    folder: &Path,
    name: &str,
    being_written: &str,
    write: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> io::Result<()> {
    create_private_folder(folder)?;
    let written = folder.join(being_written);
    let file = open_private_file(
        &written,
        OpenOptions::new().write(true).create(true).truncate(true),
    )?;
    let mut buffered = BufWriter::new(file);
    write(&mut buffered)?;
    let file = buffered
        .into_inner()
        .map_err(io::IntoInnerError::into_error)?;
    file.sync_all()?;
    fs::rename(&written, folder.join(name))
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/private/mod.rs"]
mod tests;
