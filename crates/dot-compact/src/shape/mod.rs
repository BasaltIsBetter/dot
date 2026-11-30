mod json;
mod matches;
mod paths;
mod prefix;
mod tree;

pub(crate) use self::json::{is_document, minify, minify_after_lines};
pub(crate) use self::matches::{group as group_matches, name_folder};
pub(crate) use self::paths::group as group_paths;
pub(crate) use self::prefix::{name_neighbours, note as folder_note, shared_folder};
pub(crate) use self::tree::flatten as flatten_tree;

const HUNK_START: &str = "@@ -";
const FIRST_OF_A_HUNK: char = '@';
const HUNK_END: &str = " @@";
const NEW_RANGE: &str = " +";
const RANGE_BREAK: char = ',';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hunk {
    old: usize,
    new: usize,
}

impl Hunk {
    pub(crate) fn opened_by(line: &str) -> Option<Self> {
        let ranges = line.strip_prefix(HUNK_START)?.split_once(HUNK_END)?.0;
        let (old, new) = ranges.split_once(NEW_RANGE)?;
        let hunk = Self {
            old: count_of(old)?,
            new: count_of(new)?,
        };
        (!hunk.is_read()).then_some(hunk)
    }

    pub(crate) fn after(self, line: &str) -> Option<Self> {
        let Self { old, new } = self;
        match line.as_bytes().first() {
            Some(b' ') | None => Some(Self {
                old: old.checked_sub(1)?,
                new: new.checked_sub(1)?,
            }),
            Some(b'-') => Some(Self {
                old: old.checked_sub(1)?,
                new,
            }),
            Some(b'+') => Some(Self {
                old,
                new: new.checked_sub(1)?,
            }),
            Some(b'\\') => Some(self),
            _ => None,
        }
    }

    pub(crate) const fn is_read(self) -> bool {
        self.old == 0 && self.new == 0
    }
}

pub(crate) fn may_hold_a_hunk(text: &str) -> bool {
    let mut rest = text;
    while let Some(at) = rest.find(FIRST_OF_A_HUNK) {
        rest = &rest[at..];
        if rest.starts_with(HUNK_START) {
            return true;
        }
        rest = &rest[FIRST_OF_A_HUNK.len_utf8()..];
    }
    false
}

pub(crate) fn is_diff(text: &str) -> bool {
    if !may_hold_a_hunk(text) {
        return false;
    }
    let lines: Vec<&str> = text.lines().collect();
    hunks(&lines).next().is_some()
}

pub(crate) fn hunk_bodies(lines: &[&str]) -> Vec<bool> {
    let mut in_a_body = vec![false; lines.len()];
    for body in hunks(lines) {
        in_a_body[body].fill(true);
    }
    in_a_body
}

fn hunks<'a>(lines: &'a [&'a str]) -> impl Iterator<Item = std::ops::Range<usize>> + 'a {
    let mut at = 0;
    std::iter::from_fn(move || {
        while at < lines.len() {
            let header = at;
            at += 1;
            let Some(hunk) = Hunk::opened_by(lines[header]) else {
                continue;
            };
            if let Some(length) = whole_body(hunk, &lines[at..]) {
                at += length;
                return Some(header + 1..at);
            }
        }
        None
    })
}

fn whole_body(mut hunk: Hunk, lines: &[&str]) -> Option<usize> {
    for (read, line) in lines.iter().enumerate() {
        hunk = hunk.after(line)?;
        if hunk.is_read() {
            return Some(read + 1);
        }
    }
    None
}

fn count_of(range: &str) -> Option<usize> {
    let (start, count) = range.split_once(RANGE_BREAK).unwrap_or((range, "1"));
    start.parse::<usize>().ok()?;
    count.parse().ok()
}

#[cfg(test)]
#[path = "../../../../tests/dot-compact/shape/mod.rs"]
mod tests;
