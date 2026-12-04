use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::neighbours::SERVER;

const SERVE: &str = "mcp";
const AGENTS_SERVER: &str = "dot-agents";
const SERVED_BY_DOT: &str = "sdk";
const PROJECT_VARIABLE: &str = "DOT_AGENTS_PROJECT";
const FOLDER_VARIABLE: &str = "DOT_AGENTS_FOLDER";
const EXPANDED_BY_CLAUDE_CODE: &str = "${";
const DESCRIPTION: &str = "json";
const LONGEST_AGENT_NAME: usize = 32;

/// The program that calls the agents of containers for Claude, and the folder that describes them.
#[derive(Clone, Debug)]
pub(crate) struct AgentServer {
    pub(crate) program: PathBuf,
    pub(crate) described_in: PathBuf,
}

impl AgentServer {
    /// The MCP server that has Claude Code start the program for `folder`; `None` when a path
    /// cannot be written in it.
    ///
    /// The paths travel in variables: with Dot's stand-in for its shell, Claude Code writes the
    /// program and its arguments on one unquoted line. The program lies beside that stand-in, whose
    /// own path has to be plain for Claude Code to be handed it.
    pub(crate) fn configuration(&self, folder: &Path) -> Option<Value> {
        let program = as_it_is(&self.program)?;
        let variables = json!({
            PROJECT_VARIABLE: as_it_is(folder)?,
            FOLDER_VARIABLE: as_it_is(&self.described_in)?,
        });
        Some(json!({"type": "stdio", "command": program, "args": [SERVE], "env": variables}))
    }

    pub(crate) fn describes(&self, name: &str) -> bool {
        let plain = !name.is_empty()
            && name.len() <= LONGEST_AGENT_NAME
            && name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        plain
            && self
                .described_in
                .join(name)
                .with_extension(DESCRIPTION)
                .is_file()
    }
}

/// The MCP configuration handed to Claude Code: the agents' server when there is one, and Dot's
/// own, served over Claude Code's input and output, when `with_dot` (a reply, where Dot answers:
/// its tools for subagents' questions and, among other sessions, for messages); `None` when there
/// is neither.
pub(crate) fn servers(agents: Option<Value>, with_dot: bool) -> Option<String> {
    let mut servers = Map::new();
    if let Some(agents) = agents {
        servers.insert(AGENTS_SERVER.to_owned(), agents);
    }
    if with_dot {
        servers.insert(
            SERVER.to_owned(),
            json!({"type": SERVED_BY_DOT, "name": SERVER}),
        );
    }
    (!servers.is_empty()).then(|| json!({ "mcpServers": servers }).to_string())
}

fn as_it_is(path: &Path) -> Option<&str> {
    path.to_str()
        .filter(|path| !path.contains(EXPANDED_BY_CLAUDE_CODE))
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/launch/agents.rs"]
mod tests;
