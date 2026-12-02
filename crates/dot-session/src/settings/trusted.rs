use std::path::Path;

use crate::settings::listed::Listed;

const MOST_FOLDERS: usize = 1_024;
const LONGEST_FOLDER: usize = 4_096;
const TRUSTED: Listed = Listed {
    key: "folders",
    most: MOST_FOLDERS,
    may_be_kept,
};

pub(crate) fn read(written: &[u8]) -> Vec<String> {
    TRUSTED.read(written).unwrap_or_else(|| {
        tracing::warn!("the trusted projects are not JSON Dot reads: none is trusted");
        Vec::new()
    })
}

pub(crate) fn written(folders: &[String]) -> Vec<u8> {
    TRUSTED.written(folders)
}

fn may_be_kept(folder: &str) -> bool {
    folder.len() <= LONGEST_FOLDER
        && Path::new(folder).is_absolute()
        && !folder.chars().any(char::is_control)
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/settings/trusted.rs"]
mod tests;
