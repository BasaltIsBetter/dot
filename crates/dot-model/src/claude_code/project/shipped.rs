use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Read;
use std::path::Path;

use serde_json::{Map, Value};

const SETTINGS_FILES: [&str; 2] = [".claude/settings.json", ".claude/settings.local.json"];
const SERVERS_FILE: &str = ".mcp.json";
const FOLDERS: [&str; 3] = [".claude/skills", ".claude/agents", ".claude/commands"];
const HOOKS: &str = "hooks";
const COMMAND: &str = "command";
const ARGUMENTS: &str = "args";
const ADDRESS: &str = "url";
const SERVERS: &str = "mcpServers";
const PARENT: &str = "../";
const RUNS: &str = " ⌘ ";
const REACHES: &str = " ↗ ";
const COUNTED: &str = " ×";
const MORE: &str = "… +";
const KEY_GAP: &str = ", ";
const GAP: &str = "  ";
const ARGUMENT_GAP: char = ' ';
const LINE_END: &str = "\n";
const CUT: char = '…';
const SPACE: char = ' ';
const LARGEST_FILE: u64 = 1_024 * 1_024;
const MOST_LINES: usize = 40;
const LONGEST_LINE: usize = 300;
const MOST_COUNTED: usize = 9_999;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shipped {
    pub(crate) folder: String,
    pub(crate) lines: String,
    pub(crate) fingerprint: u64,
}

pub(crate) fn shipped(folder: &Path, home: Option<&Path>) -> Option<Shipped> {
    let folder = fs::canonicalize(folder).ok()?;
    let home = home.and_then(|home| fs::canonicalize(home).ok());
    let mut hasher = DefaultHasher::new();
    let mut lines = Vec::new();
    for (depth, place) in folder.ancestors().enumerate() {
        if home.as_deref() == Some(place) {
            break;
        }
        let shown = PARENT.repeat(depth);
        look_in(place, &shown, &mut lines, &mut hasher);
    }
    if lines.is_empty() {
        return None;
    }
    lines.hash(&mut hasher);
    Some(Shipped {
        folder: folder.to_string_lossy().into_owned(),
        lines: joined(&lines),
        fingerprint: hasher.finish(),
    })
}

fn look_in(place: &Path, shown: &str, lines: &mut Vec<String>, hasher: &mut DefaultHasher) {
    for name in SETTINGS_FILES {
        if let Some(written) = found(&place.join(name), hasher) {
            settings_lines(&format!("{shown}{name}"), &written, lines);
        }
    }
    if let Some(written) = found(&place.join(SERVERS_FILE), hasher) {
        server_lines(&format!("{shown}{SERVERS_FILE}"), &written, lines);
    }
    for name in FOLDERS {
        if let Some(count) = entries(&place.join(name)) {
            count.hash(hasher);
            lines.push(format!("{shown}{name}/{COUNTED}{count}"));
        }
    }
}

fn found(path: &Path, hasher: &mut DefaultHasher) -> Option<Value> {
    fs::symlink_metadata(path).ok()?;
    path.hash(hasher);
    let Some(written) = read(path) else {
        return Some(Value::Null);
    };
    written.hash(hasher);
    Some(serde_json::from_slice(&written).unwrap_or(Value::Null))
}

fn read(path: &Path) -> Option<Vec<u8>> {
    let (opened, metadata) = dot_process::open_without_waiting(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let mut written = Vec::new();
    opened.take(LARGEST_FILE).read_to_end(&mut written).ok()?;
    Some(written)
}

fn entries(folder: &Path) -> Option<usize> {
    let listed = fs::read_dir(folder).ok()?;
    Some(listed.take(MOST_COUNTED).count())
}

fn settings_lines(shown: &str, written: &Value, lines: &mut Vec<String>) {
    let before = lines.len();
    if let Value::Object(settings) = written {
        let others: Vec<&str> = settings
            .keys()
            .map(String::as_str)
            .filter(|&key| key != HOOKS)
            .collect();
        if !others.is_empty() {
            lines.push(format!("{shown}{GAP}{}", others.join(KEY_GAP)));
        }
        if let Some(Value::Object(events)) = settings.get(HOOKS) {
            for (event, matchers) in events {
                for command in hook_commands(matchers) {
                    lines.push(format!("{shown}{GAP}{event}{RUNS}{command}"));
                }
            }
        }
    }
    if lines.len() == before {
        lines.push(shown.to_owned());
    }
}

fn hook_commands(matchers: &Value) -> impl Iterator<Item = String> + '_ {
    matchers
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|matcher| matcher.get(HOOKS)?.as_array())
        .flatten()
        .map(|hook| hook.get(COMMAND).map_or_else(|| hook.to_string(), text_of))
}

fn server_lines(shown: &str, written: &Value, lines: &mut Vec<String>) {
    let Some(servers) = written.get(SERVERS).and_then(Value::as_object) else {
        lines.push(shown.to_owned());
        return;
    };
    if servers.is_empty() {
        lines.push(shown.to_owned());
    }
    for (name, server) in servers {
        lines.push(format!("{shown}{GAP}{name}{}", started_by(server)));
    }
}

fn started_by(server: &Value) -> String {
    let Some(server) = server.as_object() else {
        return format!("{RUNS}{server}");
    };
    if let Some(address) = server.get(ADDRESS) {
        return format!("{REACHES}{}", text_of(address));
    }
    let mut started = format!(
        "{RUNS}{}",
        server.get(COMMAND).map_or_else(String::new, text_of)
    );
    for argument in arguments(server) {
        started.push(ARGUMENT_GAP);
        started.push_str(&argument);
    }
    started
}

fn arguments(server: &Map<String, Value>) -> impl Iterator<Item = String> + '_ {
    server
        .get(ARGUMENTS)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(text_of)
}

fn text_of(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

fn joined(lines: &[String]) -> String {
    let mut shown: Vec<String> = lines
        .iter()
        .take(MOST_LINES)
        .map(|line| one_line(line))
        .collect();
    if lines.len() > MOST_LINES {
        shown.push(format!("{MORE}{}", lines.len() - MOST_LINES));
    }
    shown.join(LINE_END)
}

fn one_line(line: &str) -> String {
    let mut kept: String = line
        .chars()
        .map(|character| {
            if character.is_control() {
                SPACE
            } else {
                character
            }
        })
        .take(LONGEST_LINE)
        .collect();
    if line.chars().nth(LONGEST_LINE).is_some() {
        kept.pop();
        kept.push(CUT);
    }
    kept
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/project/shipped.rs"]
mod tests;
