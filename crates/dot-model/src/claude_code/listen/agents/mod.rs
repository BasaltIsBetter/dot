mod waiting;

use std::path::Path;
use std::time::Instant;

use dot_api::{AgentEvent, ReplyEvent, ToolEnd};

use crate::change::as_shown;
use crate::claude_code::output::{AgentLine, AgentMessage};
use crate::claude_code::tools::ToolResult;
use crate::tool::shown;

use self::waiting::Waiting;

const TOKENS_UNTOLD: u64 = 0;

#[derive(Debug, Default)]
pub(crate) struct Agents {
    reports: Vec<Report>,
    in_background: Vec<String>,
    held: Vec<ReplyEvent>,
    pub(super) waiting: Waiting,
}

#[derive(Debug)]
struct Report {
    tool: String,
    text: String,
    end: ToolEnd,
}

impl Agents {
    pub(crate) fn hear(
        &mut self,
        line: AgentLine,
        folder: Option<&Path>,
        now: Instant,
        emit: &mut dyn FnMut(ReplyEvent),
    ) {
        match line {
            AgentLine::Started { tool, task, kind } => {
                self.waiting.started(task, tool.clone());
                emit(agent(tool, AgentEvent::Started { kind }));
            }
            AgentLine::Reported {
                tool,
                task,
                text,
                end,
            } => {
                if self.waiting.ended(&task) {
                    self.report(Report { tool, text, end }, now);
                }
            }
            AgentLine::Message(message) => said_and_called(message, folder, emit),
        }
    }

    pub(crate) fn hand_over_held(&mut self, emit: &mut dyn FnMut(ReplyEvent)) {
        for event in self.held.drain(..) {
            emit(event);
        }
    }

    pub(crate) fn handed_back(&mut self, tool: &str, tokens: u64) -> ReplyEvent {
        let text = self
            .reports
            .iter()
            .position(|report| report.tool == tool)
            .map_or_else(String::new, |at| self.reports.swap_remove(at).text);
        agent(tool.to_owned(), AgentEvent::Reported { text, tokens })
    }

    fn report(&mut self, report: Report, now: Instant) {
        match self
            .in_background
            .iter()
            .position(|call| *call == report.tool)
        {
            Some(at) => {
                self.in_background.swap_remove(at);
                self.hold_the_end(report, now);
            }
            None => self.reports.push(report),
        }
    }

    fn went_to_background(&mut self, tool: String, now: Instant) {
        match self.reports.iter().position(|report| report.tool == tool) {
            Some(at) => {
                let report = self.reports.swap_remove(at);
                self.hold_the_end(report, now);
            }
            None => self.in_background.push(tool),
        }
    }

    fn hold_the_end(&mut self, report: Report, now: Instant) {
        let Report { tool, text, end } = report;
        self.waiting.reported(now);
        let reported = AgentEvent::Reported {
            text,
            tokens: TOKENS_UNTOLD,
        };
        self.held.push(agent(tool.clone(), reported));
        self.held.push(ReplyEvent::ToolEnded { id: tool, end });
    }
}

fn said_and_called(message: AgentMessage, folder: Option<&Path>, emit: &mut dyn FnMut(ReplyEvent)) {
    let AgentMessage {
        tool,
        said,
        calls,
        tokens,
    } = message;
    if tokens > 0 {
        emit(agent(tool.clone(), AgentEvent::Wrote { tokens }));
    }
    for text in said {
        emit(agent(tool.clone(), AgentEvent::Said(text)));
    }
    for call in calls {
        let started = AgentEvent::ToolStarted {
            tool: shown(&call.name, &call.input, folder),
            id: call.id,
        };
        emit(agent(tool.clone(), started));
    }
}

pub(crate) fn end_tools(
    results: Vec<ToolResult>,
    (agent_of, refused, folder): (Option<String>, &[String], Option<&Path>),
    agents: &mut Agents,
    now: Instant,
    emit: &mut dyn FnMut(ReplyEvent),
) {
    for result in results {
        let end = if refused.contains(&result.id) {
            ToolEnd::Refused
        } else if result.is_error {
            ToolEnd::Failed
        } else {
            ToolEnd::Done(result.detail)
        };
        let id = result.id;
        if let Some(parent) = &agent_of {
            emit(agent(parent.clone(), AgentEvent::ToolEnded { id, end }));
            continue;
        }
        if result.in_background {
            agents.went_to_background(id, now);
            continue;
        }
        agents.waiting.call_ended(&id);
        if let (ToolEnd::Done(_), Some(change)) = (&end, result.change) {
            let change = as_shown(change, folder);
            emit(ReplyEvent::ToolChanged {
                id: id.clone(),
                change: Box::new(change),
            });
        }
        if let Some(tokens) = result.agent_tokens {
            emit(agents.handed_back(&id, tokens));
        }
        emit(ReplyEvent::ToolEnded { id, end });
    }
}

fn agent(id: String, event: AgentEvent) -> ReplyEvent {
    ReplyEvent::Agent { id, event }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-model/claude_code/listen/agents/mod.rs"]
mod tests;
