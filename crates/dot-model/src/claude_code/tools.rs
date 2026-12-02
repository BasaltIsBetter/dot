use dot_api::{Detail, FileChange};
use dot_process::line_count;
use serde::Deserialize;
use serde_json::Value;

use crate::change::of_claude_code;
use crate::claude_code::listing::is_a_plain_name;
use crate::claude_code::output::tokens_handed_back;

const TOOL_RESULT: &str = "tool_result";
const IS_ASYNC: &str = "isAsync";
const SUCCESS: &str = "success";
const COMMAND_NAME: &str = "commandName";
const ADDED: char = '+';
const REMOVED: char = '-';

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ToolResult {
    pub(crate) id: String,
    pub(crate) is_error: bool,
    pub(crate) detail: Detail,
    pub(crate) agent_tokens: Option<u64>,
    pub(crate) in_background: bool,
    pub(crate) change: Option<FileChange>,
    pub(crate) skill: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct UserLine {
    message: UserContent,
    #[serde(default)]
    parent_tool_use_id: Option<String>,
    #[serde(default)]
    tool_use_result: Value,
}

#[derive(Deserialize)]
struct UserContent {
    #[serde(default)]
    content: Value,
}

#[derive(Deserialize)]
struct ResultBlock {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    tool_use_id: String,
    #[serde(default)]
    is_error: bool,
}

pub(crate) fn tool_results(line: UserLine) -> (Option<String>, Vec<ToolResult>) {
    let Value::Array(blocks) = line.message.content else {
        return (line.parent_tool_use_id, Vec::new());
    };
    let detail = detail_of(&line.tool_use_result);
    let agent_tokens = tokens_handed_back(&line.tool_use_result);
    let in_background = line.tool_use_result.get(IS_ASYNC) == Some(&Value::Bool(true));
    let blocks: Vec<ResultBlock> = blocks
        .into_iter()
        .filter_map(|block| ResultBlock::deserialize(block).ok())
        .filter(|block| block.kind == TOOL_RESULT)
        .collect();
    let alone_and_done = matches!(blocks.as_slice(), [block] if !block.is_error);
    let mut change = alone_and_done
        .then(|| of_claude_code(&line.tool_use_result))
        .flatten();
    let mut skill = alone_and_done
        .then(|| loaded_skill(&line.tool_use_result))
        .flatten();
    let results = blocks
        .into_iter()
        .map(|block| ToolResult {
            id: block.tool_use_id,
            is_error: block.is_error,
            detail,
            agent_tokens,
            in_background,
            change: change.take(),
            skill: skill.take(),
        })
        .collect();
    (line.parent_tool_use_id, results)
}

fn loaded_skill(result: &Value) -> Option<String> {
    if result.get(SUCCESS) != Some(&Value::Bool(true)) {
        return None;
    }
    let name = result.get(COMMAND_NAME).and_then(Value::as_str)?;
    is_a_plain_name(name).then(|| name.to_owned())
}

fn detail_of(result: &Value) -> Detail {
    let number = |key: &str| result.get(key).and_then(Value::as_u64);
    if let Some(Value::Array(hunks)) = result.get("structuredPatch") {
        let (added, removed) = changes(hunks);
        let created = result.get("content").and_then(Value::as_str);
        if added == 0
            && removed == 0
            && let Some(created) = created
        {
            return Detail::Changes {
                added: line_count(created.as_bytes()),
                removed: 0,
            };
        }
        return Detail::Changes { added, removed };
    }
    if let Some(lines) = result.get("file").and_then(|file| file.get("numLines")) {
        return lines.as_u64().map_or(Detail::Nothing, Detail::Lines);
    }
    if let Some(lines) = number("numLines").filter(|_| result.get("content").is_some()) {
        return Detail::Matches(lines);
    }
    number("numFiles").map_or(Detail::Nothing, Detail::Files)
}

fn changes(hunks: &[Value]) -> (u64, u64) {
    let lines = hunks
        .iter()
        .filter_map(|hunk| hunk.get("lines").and_then(Value::as_array))
        .flatten()
        .filter_map(Value::as_str);
    lines.fold((0, 0), |(added, removed), line| {
        if line.starts_with(ADDED) {
            (added + 1, removed)
        } else if line.starts_with(REMOVED) {
            (added, removed + 1)
        } else {
            (added, removed)
        }
    })
}

#[cfg(test)]
#[path = "../../../../tests/dot-model/claude_code/tools.rs"]
mod tests;
