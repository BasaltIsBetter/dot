use std::collections::BTreeMap;

use dot_api::Hue;
use dot_transcript::Ink;

pub(crate) const FAVORITES_COLOR: [u8; 3] = [0xf5, 0xc5, 0x42];
pub(crate) const OTHERS_COLOR: [u8; 3] = Ink::Secondary.rgb();
const NAMESPACE_MARK: char = ':';
const WORD_MARK: char = '-';
const SMALLEST_FAMILY: usize = 2;
const FAMILY_HUES: [Hue; 6] = [
    Hue::Blue,
    Hue::Cyan,
    Hue::Pink,
    Hue::Green,
    Hue::Violet,
    Hue::Orange,
];

pub(crate) fn stem_of(name: &str) -> Option<&str> {
    if let Some((namespace, _)) = name.split_once(NAMESPACE_MARK) {
        return Some(namespace).filter(|namespace| !namespace.is_empty());
    }
    let (prefix, _) = name.split_once(WORD_MARK)?;
    Some(prefix.trim_end_matches(|letter: char| letter.is_ascii_digit()))
        .filter(|stem| !stem.is_empty())
}

pub(crate) fn shared_part(name: &str) -> usize {
    let mark = if name.contains(NAMESPACE_MARK) {
        NAMESPACE_MARK
    } else {
        WORD_MARK
    };
    name.find(mark)
        .filter(|&at| at + mark.len_utf8() < name.len())
        .map_or(0, |at| name[..=at].chars().count())
}

pub(crate) fn families_of<'a>(names: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut counted = BTreeMap::<&str, usize>::new();
    for stem in names.filter_map(stem_of) {
        *counted.entry(stem).or_default() += 1;
    }
    let mut families: Vec<(&str, usize)> = counted
        .into_iter()
        .filter(|&(_, count)| count >= SMALLEST_FAMILY)
        .collect();
    families.sort_by(|first, second| second.1.cmp(&first.1).then(first.0.cmp(second.0)));
    families
        .into_iter()
        .map(|(stem, _)| stem.to_owned())
        .collect()
}

pub(crate) fn family_color(family: Option<usize>, live: Hue) -> [u8; 3] {
    let Some(index) = family else {
        return OTHERS_COLOR;
    };
    FAMILY_HUES
        .iter()
        .filter(|&&hue| hue != live)
        .nth(index)
        .map_or(OTHERS_COLOR, |hue| hue.rgb())
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/stock/family.rs"]
mod tests;
