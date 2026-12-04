use dot_api::{Detail, Neighbours, ToolOutput};
use serde_json::{Value, json};

use crate::neighbours::words;
use crate::question::{ASK_DEFINITION, ASK_TOOL};

pub(crate) const MESSAGE_SESSION: &str = "message_session";
pub(crate) const SERVER: &str = "dot";
pub(crate) const MESSAGE_TOOL: &str = "mcp__dot__message_session";
pub(crate) const AGENTS_ASK_TOOL: &str = "mcp__dot__ask_user_question";

const AGENTS_ASK_DESCRIPTION: &str = "Puts one to four multiple-choice questions to the user and \
waits for their answers, for a subagent: subagents have no AskUserQuestion. When you need the \
user's decision to go on, use it rather than guessing. The user may always answer in their own \
words, so do not add an Other option. If you recommend an option, make it the first one and add \
(Recommended) at the end of its label. The main agent uses AskUserQuestion instead.";
const DESCRIPTION: &str = "description";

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
            let mut tools = vec![agents_ask_definition()];
            if neighbours.is_some() {
                tools.push(definition(MESSAGE_DEFINITION));
            }
            json!({ "tools": tools })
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

pub(crate) fn asked(message: &Value) -> Option<(&Value, &Value)> {
    let calls = message.get("method").and_then(Value::as_str) == Some("tools/call");
    let params = &message["params"];
    let asks = params["name"].as_str() == Some(ASK_TOOL);
    let id = message.get("id")?;
    (calls && asks).then_some((id, &params["arguments"]))
}

pub(crate) fn tool_result(id: &Value, text: &str, is_error: bool) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result_of(text, is_error)})
}

fn called(arguments: &Value, neighbours: &dyn Neighbours) -> Value {
    match sent(arguments, neighbours) {
        Ok(said) => result_of(&said, false),
        Err(said) => result_of(&said, true),
    }
}

fn result_of(text: &str, is_error: bool) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": is_error})
}

fn sent(input: &Value, neighbours: &dyn Neighbours) -> Result<String, String> {
    let field = |key: &str| input.get(key).and_then(Value::as_str).unwrap_or_default();
    let to = field("to");
    words::sent(to, neighbours.send(to, field("text")))
}

fn agents_ask_definition() -> Value {
    let mut definition = definition(ASK_DEFINITION);
    definition[DESCRIPTION] = Value::from(AGENTS_ASK_DESCRIPTION);
    definition
}

fn definition(written: &str) -> Value {
    let mut definition: Value = serde_json::from_str(written).unwrap_or_else(|_| json!({}));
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
