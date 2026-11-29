use dot_api::{Detail, Neighbours, ToolOutput};
use serde_json::{Value, json};

use crate::neighbours::words;

pub(crate) const MESSAGE_SESSION: &str = "message_session";
pub(crate) const SERVER: &str = "dot";
pub(crate) const MESSAGE_TOOL: &str = "mcp__dot__message_session";

pub(crate) const MESSAGE_DEFINITION: &str = r#"{"name":"message_session","description":"Writes a short message to another session of this Dot window: another conversation with Claude, often in the same project. Its Claude reads it at the start of its next reply, and the user sees it in both sessions. Use it only to work together on shared files: say what you are about to change, ask a session to leave a file alone for now, or hand work over. Never use it to chat, nor to ask for anything the user did not ask for.","input_schema":{"type":"object","properties":{"to":{"type":"string","description":"The session's name, as the window shows it, such as Session 2."},"text":{"type":"string","description":"The message: one or two sentences, 1,000 characters at most."}},"required":["to","text"],"additionalProperties":false}}"#;

const PROTOCOL: &str = "2025-11-25";
const INPUT_SCHEMA: &str = "input_schema";
const METHOD_NOT_FOUND: i32 = -32_601;
const INVALID_PARAMETERS: i32 = -32_602;
const NO_SUCH_METHOD: &str = "Dot does not answer this method.";
const NO_SUCH_TOOL: &str = "Dot has no tool by this name.";

pub(crate) fn run(input: &Value, neighbours: &dyn Neighbours) -> ToolOutput {
    match sent(input, neighbours) {
        Ok(said) => ToolOutput::done(said, Detail::Nothing),
        Err(said) => ToolOutput::failed(said),
    }
}

pub(crate) fn answer(message: &Value, neighbours: Option<&dyn Neighbours>) -> Value {
    let Some(id) = message.get("id") else {
        return json!({"jsonrpc": "2.0", "result": {}, "id": 0});
    };
    let result = match message.get("method").and_then(Value::as_str) {
        Some("initialize") => json!({
            "protocolVersion": message["params"]["protocolVersion"].as_str().unwrap_or(PROTOCOL),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": SERVER, "version": env!("CARGO_PKG_VERSION")},
        }),
        Some("tools/list") => {
            json!({"tools": neighbours.map_or_else(Vec::new, |_| vec![definition()])})
        }
        Some("tools/call") => match (message["params"]["name"].as_str(), neighbours) {
            (Some(MESSAGE_SESSION), Some(neighbours)) => {
                called(&message["params"]["arguments"], neighbours)
            }
            _ => return failure(id, INVALID_PARAMETERS, NO_SUCH_TOOL),
        },
        _ => return failure(id, METHOD_NOT_FOUND, NO_SUCH_METHOD),
    };
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn called(arguments: &Value, neighbours: &dyn Neighbours) -> Value {
    let (text, is_error) = match sent(arguments, neighbours) {
        Ok(said) => (said, false),
        Err(said) => (said, true),
    };
    json!({"content": [{"type": "text", "text": text}], "isError": is_error})
}

fn sent(input: &Value, neighbours: &dyn Neighbours) -> Result<String, String> {
    let field = |key: &str| input.get(key).and_then(Value::as_str).unwrap_or_default();
    let to = field("to");
    words::sent(to, neighbours.send(to, field("text")))
}

fn definition() -> Value {
    let mut definition: Value =
        serde_json::from_str(MESSAGE_DEFINITION).unwrap_or_else(|_| json!({}));
    if let Some(fields) = definition.as_object_mut()
        && let Some(schema) = fields.remove(INPUT_SCHEMA)
    {
        fields.insert("inputSchema".to_owned(), schema);
    }
    definition
}

fn failure(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

#[cfg(test)]
#[path = "../../../../tests/dot-model/neighbours/server.rs"]
mod tests;
