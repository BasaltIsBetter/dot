use serde_json::{Map, Value};

const HOOKS: &str = "hooks";
const COMMAND: &str = "command";
const ARGUMENTS: &str = "args";
const ADDRESS: &str = "url";
const KIND: &str = "type";
const SERVERS: &str = "mcpServers";
const RUNS: &str = " ⌘ ";
const REACHES: &str = " ↗ ";
const SET: &str = " = ";
const GAP: &str = "  ";
const LINE_END: &str = "\n";
const SPACE: char = ' ';

pub(super) fn settings_lines(shown: &str, written: &Value, lines: &mut Vec<String>) {
    let before = lines.len();
    match written {
        Value::Object(settings) => {
            for (key, value) in settings {
                if key == HOOKS {
                    hook_lines(shown, value, lines);
                } else {
                    lines.push(format!("{shown}{GAP}{key}{SET}{}", text_of(value)));
                }
            }
        }
        other => lines.push(format!("{shown}{GAP}{other}")),
    }
    if lines.len() == before {
        lines.push(shown.to_owned());
    }
}

fn hook_lines(shown: &str, hooks: &Value, lines: &mut Vec<String>) {
    let Some(events) = hooks.as_object() else {
        lines.push(format!("{shown}{GAP}{HOOKS}{SET}{hooks}"));
        return;
    };
    for (event, matchers) in events {
        for command in hook_commands(matchers) {
            lines.push(format!("{shown}{GAP}{event}{RUNS}{command}"));
        }
    }
}

fn hook_commands(matchers: &Value) -> Vec<String> {
    let Some(matchers) = matchers.as_array() else {
        return vec![matchers.to_string()];
    };
    matchers
        .iter()
        .flat_map(
            |matcher| match matcher.get(HOOKS).and_then(Value::as_array) {
                Some(hooks) => hooks
                    .iter()
                    .map(|hook| hook.get(COMMAND).map_or_else(|| hook.to_string(), text_of))
                    .collect(),
                None => vec![matcher.to_string()],
            },
        )
        .collect()
}

pub(super) fn server_lines(shown: &str, written: &Value, lines: &mut Vec<String>) {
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
        started.push(SPACE);
        started.push_str(&argument);
    }
    let rest: Map<String, Value> = server
        .iter()
        .filter(|(key, _)| ![COMMAND, ARGUMENTS, KIND].contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    if !rest.is_empty() {
        started.push_str(GAP);
        started.push_str(&Value::Object(rest).to_string());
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

pub(super) fn joined(lines: &[String]) -> String {
    let shown: Vec<String> = lines.iter().map(|line| one_line(line)).collect();
    shown.join(LINE_END)
}

fn one_line(line: &str) -> String {
    line.chars()
        .map(|character| {
            if character.is_control() {
                SPACE
            } else {
                character
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/project/lines.rs"]
mod tests;
