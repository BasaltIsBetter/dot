mod response;

use std::path::Path;

use dot_api::{Action, Permission, Questions, ToolKind, Toolbox};
use serde::Deserialize;
use serde_json::Value;

use crate::neighbours::{AGENTS_ASK_TOOL, MESSAGE_TOOL, SERVER};
use crate::question::{ASK_USER_QUESTION, questions_of};
use crate::tool::described;

const CAN_USE_TOOL: &str = "can_use_tool";
const MCP_MESSAGE: &str = "mcp_message";
const SERVED_BY_DOT: &str = "sdk";
const SEARCHED: &str = "path";

#[derive(Debug)]
pub(crate) struct ControlRequest {
    pub(crate) request_id: Value,
    pub(crate) request: Request,
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct Request {
    subtype: String,
    #[serde(default)]
    tool_name: String,
    #[serde(default)]
    input: Value,
    #[serde(default)]
    tool_use_id: String,
    #[serde(default)]
    server_name: String,
    #[serde(default)]
    message: Value,
    #[serde(default)]
    mcp_server: Option<McpServer>,
}

#[derive(Debug, Default, Deserialize)]
struct McpServer {
    #[serde(default)]
    name: String,
    #[serde(default)]
    source: String,
}

impl ControlRequest {
    pub(crate) fn permission(&self, toolbox: &impl Toolbox) -> Option<Permission> {
        let request = &self.request;
        if request.subtype != CAN_USE_TOOL {
            return None;
        }
        Some(Permission {
            tool_id: request.tool_use_id.clone(),
            action: request.action(toolbox),
        })
    }

    pub(crate) fn questions(&self) -> Option<Questions> {
        let request = &self.request;
        let built_in = request.mcp_server.is_none();
        let asks = request.subtype == CAN_USE_TOOL && request.tool_name == ASK_USER_QUESTION;
        if !(asks && built_in) {
            return None;
        }
        questions_of(&request.tool_use_id, &request.input)
    }

    pub(crate) fn served_by_dot(&self) -> Option<&Value> {
        let request = &self.request;
        (request.subtype == MCP_MESSAGE && request.server_name == SERVER)
            .then_some(&request.message)
    }

    pub(crate) fn uses_dot_s_tool(&self) -> bool {
        let request = &self.request;
        request.subtype == CAN_USE_TOOL
            && [MESSAGE_TOOL, AGENTS_ASK_TOOL].contains(&request.tool_name.as_str())
            && request
                .mcp_server
                .as_ref()
                .is_some_and(|server| server.name == SERVER && server.source == SERVED_BY_DOT)
    }

    pub(crate) fn written_file(&self) -> Option<&str> {
        let request = &self.request;
        if request.subtype != CAN_USE_TOOL {
            return None;
        }
        match described(&request.tool_name, &request.input) {
            (ToolKind::Write | ToolKind::Edit, path) => Some(path),
            _ => None,
        }
    }
}

impl Request {
    fn action(&self, toolbox: &impl Toolbox) -> Action {
        let (kind, subject) = described(&self.tool_name, &self.input);
        let subject = subject.to_owned();
        match kind {
            ToolKind::Run => Action::Run { command: subject },
            ToolKind::Write | ToolKind::Edit => self.change(subject, toolbox),
            ToolKind::Read => Action::ReadOutside { path: subject },
            ToolKind::FindFiles | ToolKind::SearchText => Action::ReadOutside {
                path: self.searched(),
            },
            ToolKind::Fetch => Action::Fetch { url: subject },
            ToolKind::SearchWeb => Action::SearchWeb { query: subject },
            ToolKind::Delegate | ToolKind::Message => Action::Use {
                tool: self.tool_name.clone(),
                input: String::new(),
            },
            ToolKind::Skill | ToolKind::Other => self.use_of_the_tool(),
        }
    }

    fn change(&self, path: String, toolbox: &impl Toolbox) -> Action {
        if path.is_empty() {
            return self.use_of_the_tool();
        }
        let plain = Path::new(&path).is_absolute() && path.trim() == path;
        match toolbox.inside(&path).filter(|_| plain) {
            Some(inside) => Action::Change { path: inside },
            None => Action::ChangeOutside { path },
        }
    }

    fn searched(&self) -> String {
        let folder = self.input.get(SEARCHED).and_then(Value::as_str);
        folder.unwrap_or_default().to_owned()
    }

    fn use_of_the_tool(&self) -> Action {
        Action::Use {
            tool: self.tool_name.clone(),
            input: self.input.to_string(),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/control/mod.rs"]
pub(crate) mod tests;
