use crate::settings::listed::Listed;

const MOST_FAVORITES: usize = 1_024;
const LONGEST_NAME: usize = 256;
const FAVORITES: Listed = Listed {
    key: "favorites",
    most: MOST_FAVORITES,
    may_be_kept,
};

pub(crate) fn read(written: &[u8]) -> Vec<String> {
    FAVORITES.read(written).unwrap_or_else(|| {
        tracing::warn!("the favourite skills are not JSON Dot reads: none is kept");
        Vec::new()
    })
}

pub(crate) fn written(names: &[String]) -> Vec<u8> {
    FAVORITES.written(names)
}

fn may_be_kept(name: &str) -> bool {
    !name.is_empty() && name.len() <= LONGEST_NAME && !name.chars().any(char::is_control)
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/settings/favorites.rs"]
mod tests;
