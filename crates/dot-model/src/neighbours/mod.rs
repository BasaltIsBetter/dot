mod server;
mod sightings;
mod words;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use dot_api::{Detail, Neighbours, Prompt, ReplyEvent, ToolEnd, ToolKind, ToolUse};

use crate::tool::relative;

pub(crate) use self::server::{
    AGENTS_ASK_TOOL, MESSAGE_DEFINITION, MESSAGE_SESSION, MESSAGE_TOOL, SERVER,
};
pub(crate) use self::sightings::Sightings;

pub(crate) mod tool {
    pub(crate) use super::server::{answer, asked, run, tool_result};
    pub(crate) use super::words::sending;
}

const HEARD: &str = "dot-message-";
const NOTE_GAP: &str = "\n\n";

pub(crate) struct Visit<'a> {
    neighbours: &'a dyn Neighbours,
    sightings: Sightings<'a>,
}

impl<'a> Visit<'a> {
    pub(crate) fn begin(
        neighbours: &'a dyn Neighbours,
        folder: Option<&Path>,
        prompt: &mut Prompt,
        on_event: &mut dyn FnMut(ReplyEvent),
    ) -> Self {
        let root = folder.and_then(|folder| fs::canonicalize(folder).ok());
        if let Some(briefing) = neighbours.begin(root.as_deref(), &prompt.text, Instant::now()) {
            for (index, message) in briefing.messages.iter().enumerate() {
                let id = format!("{HEARD}{index}");
                on_event(ReplyEvent::ToolStarted {
                    id: id.clone(),
                    tool: ToolUse {
                        kind: ToolKind::Message,
                        subject: words::heard(message),
                    },
                });
                on_event(ReplyEvent::ToolEnded {
                    id,
                    end: ToolEnd::Done(Detail::Nothing),
                });
            }
            if !prompt.text.is_empty() {
                prompt.text.push_str(NOTE_GAP);
            }
            prompt.text.push_str(&words::note(&briefing));
        }
        Self {
            neighbours,
            sightings: Sightings::new(neighbours, folder.map(Path::to_path_buf)),
        }
    }

    pub(crate) fn notice(&mut self, event: &ReplyEvent) {
        self.sightings.notice(event);
    }
}

impl Drop for Visit<'_> {
    fn drop(&mut self) {
        self.neighbours.end(Instant::now());
    }
}

pub(crate) fn clash(
    path: &str,
    folder: Option<&Path>,
    neighbours: &dyn Neighbours,
) -> Option<String> {
    let file = located(path, folder)?;
    if !file.exists() {
        return None;
    }
    let clash = neighbours.clash(&file, Instant::now())?;
    Some(words::clash(&relative(path, folder), &clash))
}

pub(crate) fn wrote(path: &str, folder: Option<&Path>, neighbours: &dyn Neighbours) {
    if let Some(file) = located(path, folder) {
        neighbours.wrote(&file, Instant::now());
    }
}

pub(crate) fn located(path: &str, folder: Option<&Path>) -> Option<PathBuf> {
    if path.is_empty() {
        return None;
    }
    let path = Path::new(path);
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        folder?.join(path)
    };
    if let Ok(found) = fs::canonicalize(&absolute) {
        return Some(found);
    }
    let (parent, name) = (absolute.parent()?, absolute.file_name()?);
    Some(fs::canonicalize(parent).map_or_else(|_| absolute.clone(), |parent| parent.join(name)))
}

#[cfg(test)]
#[path = "../../../../tests/dot-model/neighbours/mod.rs"]
pub(crate) mod tests;
