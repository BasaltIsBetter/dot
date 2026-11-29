use std::path::PathBuf;
use std::time::Instant;

use dot_api::{AgentEvent, Neighbours, ReplyEvent, ToolEnd, ToolKind, ToolUse};

use crate::neighbours::located;

pub(crate) struct Sightings<'a> {
    neighbours: &'a dyn Neighbours,
    folder: Option<PathBuf>,
    reading: Vec<(String, String)>,
}

impl<'a> Sightings<'a> {
    pub(crate) const fn new(neighbours: &'a dyn Neighbours, folder: Option<PathBuf>) -> Self {
        Self {
            neighbours,
            folder,
            reading: Vec::new(),
        }
    }

    pub(crate) fn notice(&mut self, event: &ReplyEvent) {
        match event {
            ReplyEvent::ToolStarted { id, tool }
            | ReplyEvent::Agent {
                event: AgentEvent::ToolStarted { id, tool },
                ..
            } => self.started(id, tool),
            ReplyEvent::ToolEnded { id, end }
            | ReplyEvent::Agent {
                event: AgentEvent::ToolEnded { id, end },
                ..
            } => self.ended(id, *end),
            ReplyEvent::ToolChanged { change, .. } => {
                if let Some(file) = located(&change.path, self.folder.as_deref()) {
                    self.neighbours.wrote(&file, Instant::now());
                }
            }
            _ => {}
        }
    }

    fn started(&mut self, id: &str, tool: &ToolUse) {
        if tool.kind == ToolKind::Read {
            self.reading.push((id.to_owned(), tool.subject.clone()));
        }
    }

    fn ended(&mut self, id: &str, end: ToolEnd) {
        let Some(index) = self.reading.iter().position(|(read, _)| read == id) else {
            return;
        };
        let (_, subject) = self.reading.swap_remove(index);
        if !matches!(end, ToolEnd::Done(_)) {
            return;
        }
        if let Some(file) = located(&subject, self.folder.as_deref()) {
            self.neighbours.read(&file, Instant::now());
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-model/neighbours/sightings.rs"]
mod tests;
