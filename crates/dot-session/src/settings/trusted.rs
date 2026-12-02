use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};

const FOLDERS: &str = "folders";
const MOST_FOLDERS: usize = 1_024;
const LONGEST_FOLDER: usize = 4_096;
const LINE_END: u8 = b'\n';

pub(crate) fn read(written: &[u8]) -> Vec<String> {
    let Ok(kept) = serde_json::from_slice::<Value>(written) else {
        tracing::warn!("the trusted projects are not JSON Dot reads: none is trusted");
        return Vec::new();
    };
    let folders = kept
        .get(FOLDERS)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str);
    kept_once(folders)
}

pub(crate) fn written(folders: &[String]) -> Vec<u8> {
    let kept = kept_once(folders.iter().map(String::as_str));
    let mut bytes = json!({ FOLDERS: kept }).to_string().into_bytes();
    bytes.push(LINE_END);
    bytes
}

fn kept_once<'a>(folders: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    folders
        .filter(|folder| may_be_kept(folder))
        .filter(|folder| seen.insert(*folder))
        .take(MOST_FOLDERS)
        .map(str::to_owned)
        .collect()
}

fn may_be_kept(folder: &str) -> bool {
    folder.len() <= LONGEST_FOLDER
        && Path::new(folder).is_absolute()
        && !folder.chars().any(char::is_control)
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/settings/trusted.rs"]
mod tests;
