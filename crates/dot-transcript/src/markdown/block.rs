use crate::code::CodeLanguage;

const SPACE: char = ' ';
const HASH: char = '#';
const BACKTICK: char = '`';
const TILDE: char = '~';
const PIPE: char = '|';
const EXTENSION_MARK: char = '.';
const INFO_SEPARATOR: char = ',';
const DEEPEST_HEADING: usize = 6;
const MOST_HEADING_INDENT: usize = 3;
const SHORTEST_FENCE: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Fence {
    marker: char,
    length: usize,
    pub(super) language: CodeLanguage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Opening {
    Prose { skip: usize, heading: bool },
    Table,
    Code,
    Opens(Fence),
    Closes,
}

impl Opening {
    pub(super) const PLAIN: Self = Self::Prose {
        skip: 0,
        heading: false,
    };
}

pub(super) fn opening(raw: &str, fence: Option<&Fence>, complete: bool) -> Option<Opening> {
    match fence {
        Some(fence) => inside(raw, fence, complete),
        None => outside(raw, complete),
    }
}

fn inside(raw: &str, fence: &Fence, complete: bool) -> Option<Opening> {
    let trimmed = raw.trim_start_matches(SPACE);
    let markers = run_length(trimmed, fence.marker);
    if !trimmed[markers..].trim_start_matches(SPACE).is_empty() {
        return Some(Opening::Code);
    }
    if !complete {
        return None;
    }
    if markers >= fence.length {
        Some(Opening::Closes)
    } else {
        Some(Opening::Code)
    }
}

fn outside(raw: &str, complete: bool) -> Option<Opening> {
    let trimmed = raw.trim_start_matches(SPACE);
    let indent = raw.len() - trimmed.len();
    let Some(first) = trimmed.chars().next() else {
        return complete.then_some(Opening::PLAIN);
    };
    match first {
        BACKTICK | TILDE => fence_opening(trimmed, first, complete),
        HASH if indent <= MOST_HEADING_INDENT => heading(trimmed, indent, complete),
        PIPE => Some(Opening::Table),
        _ => Some(Opening::PLAIN),
    }
}

fn fence_opening(trimmed: &str, marker: char, complete: bool) -> Option<Opening> {
    let length = run_length(trimmed, marker);
    if length < SHORTEST_FENCE {
        let may_grow = length == trimmed.len() && !complete;
        return (!may_grow).then_some(Opening::PLAIN);
    }
    if !complete {
        return None;
    }
    let info = trimmed[length..].trim();
    if marker == BACKTICK && info.contains(BACKTICK) {
        return Some(Opening::PLAIN);
    }
    Some(Opening::Opens(Fence {
        marker,
        length,
        language: language_of(info),
    }))
}

fn heading(trimmed: &str, indent: usize, complete: bool) -> Option<Opening> {
    let hashes = run_length(trimmed, HASH);
    if hashes > DEEPEST_HEADING {
        return Some(Opening::PLAIN);
    }
    let after = &trimmed[hashes..];
    let title = after.trim_start_matches(SPACE);
    let spaces = after.len() - title.len();
    let heading = Opening::Prose {
        skip: indent + hashes + spaces,
        heading: true,
    };
    if title.is_empty() {
        return complete.then_some(heading);
    }
    if spaces == 0 {
        return Some(Opening::PLAIN);
    }
    Some(heading)
}

fn language_of(info: &str) -> CodeLanguage {
    let name = info
        .split(|character: char| character.is_whitespace() || character == INFO_SEPARATOR)
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let extension = match name.as_str() {
        "rust" => "rs",
        "javascript" | "typescript" | "node" => "js",
        "python" | "python3" => "py",
        "golang" => "go",
        "bash" | "shell" | "console" | "shellsession" => "sh",
        "c++" => "cpp",
        "csharp" | "c#" => "cs",
        "kotlin" => "kt",
        "objc" | "objective-c" => "m",
        other => other,
    };
    CodeLanguage::of(&format!("{EXTENSION_MARK}{extension}"))
}

fn run_length(text: &str, marker: char) -> usize {
    text.chars()
        .take_while(|&character| character == marker)
        .count()
}

#[cfg(test)]
#[path = "../../../../tests/dot-transcript/markdown/block.rs"]
mod tests;
