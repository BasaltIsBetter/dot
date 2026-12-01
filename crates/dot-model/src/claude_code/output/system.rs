use std::borrow::Cow;

use dot_api::{Detail, ToolEnd};
use serde::Deserialize;

use crate::claude_code::output::{AgentLine, Line};

const COMPACT_BOUNDARY: &str = "compact_boundary";
const STATUS: &str = "status";
const REQUESTING: &str = "requesting";
const TASK_STARTED: &str = "task_started";
const TASK_NOTIFICATION: &str = "task_notification";
const LOCAL_AGENT: &str = "local_agent";
const FAILED: &str = "failed";
const STOPPED: &str = "stopped";
const KILLED: &str = "killed";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub(crate) struct Compaction {
    #[serde(rename = "pre_tokens")]
    pub(crate) before: u64,
    #[serde(rename = "post_tokens")]
    pub(crate) after: u64,
}

#[derive(Deserialize)]
struct SystemLine<'a> {
    session_id: Option<String>,
    #[serde(borrow)]
    subtype: Option<Cow<'a, str>>,
    #[serde(borrow)]
    status: Option<Cow<'a, str>>,
    compact_metadata: Option<Compaction>,
    task_id: Option<String>,
    tool_use_id: Option<String>,
    #[serde(borrow)]
    task_type: Option<Cow<'a, str>>,
    subagent_type: Option<String>,
    #[serde(default)]
    owned_by_subagent: bool,
    summary: Option<String>,
}

pub(super) fn parse(line: &[u8]) -> serde_json::Result<Line> {
    let mut line: SystemLine<'_> = serde_json::from_slice(line)?;
    if line.is(STATUS) && line.status.as_deref() == Some(REQUESTING) {
        return Ok(Line::Requesting);
    }
    if let Some(agent) = line.about_an_agent() {
        return Ok(Line::Agent(agent));
    }
    let on_a_boundary = line.is(COMPACT_BOUNDARY);
    Ok(Line::System {
        session_id: line.session_id,
        compaction: line.compact_metadata.filter(|_| on_a_boundary),
    })
}

impl SystemLine<'_> {
    fn is(&self, subtype: &str) -> bool {
        self.subtype.as_deref() == Some(subtype)
    }

    fn about_an_agent(&mut self) -> Option<AgentLine> {
        if self.owned_by_subagent {
            return None;
        }
        let task = self.task_id.take()?;
        let tool = self.tool_use_id.take()?;
        if self.is(TASK_STARTED) {
            let local = self
                .task_type
                .as_deref()
                .is_none_or(|kind| kind == LOCAL_AGENT);
            let kind = self.subagent_type.take().filter(|_| local)?;
            return Some(AgentLine::Started { tool, task, kind });
        }
        self.is(TASK_NOTIFICATION).then(|| AgentLine::Reported {
            tool,
            task,
            text: self.summary.take().unwrap_or_default(),
            end: ended(self.status.as_deref()),
        })
    }
}

fn ended(status: Option<&str>) -> ToolEnd {
    match status {
        Some(FAILED) => ToolEnd::Failed,
        Some(STOPPED | KILLED) => ToolEnd::Stopped,
        _ => ToolEnd::Done(Detail::Nothing),
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/output/system.rs"]
mod tests;
