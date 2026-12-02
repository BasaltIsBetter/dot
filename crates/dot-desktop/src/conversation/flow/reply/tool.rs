use std::time::Duration;

use dot_api::{Detail, Text, ToolEnd, ToolKind, ToolUse, Translator};

use crate::conversation::flow::reveal::revealed_within;
use crate::status_bar::seconds;
use dot_transcript::{Aside, Glyph, Tool, truncated};

const SUBJECT_MOST_CHARACTERS: usize = 240;
const MESSAGE_MOST_CHARACTERS: usize = 1_200;
const RESULT_GAP: &str = "  ";
const DURATION_GAP: &str = " · ";
const COMMAND_MARK: &str = "⌘ ";
const DONE: &str = "✓";
const FAILED_EXIT: &str = "✗";
const FOUND: &str = "×";
const WEB_SCHEMES: [&str; 2] = ["https://", "http://"];
const PATH_SEPARATOR: char = '/';
const LINE_BREAK_SHOWN: &str = " ⏎ ";
const LINE_ENDS: [char; 2] = ['\n', '\r'];
const SPACE: char = ' ';

pub(super) fn started(tool: &ToolUse, translator: &impl Translator) -> Tool {
    if tool.kind == ToolKind::Message {
        return Tool {
            glyph: Glyph::Message,
            label: revealed_within(&tool.subject, MESSAGE_MOST_CHARACTERS),
        };
    }
    let subject = one_row(&tool.subject);
    let label = match tool.kind {
        ToolKind::Read | ToolKind::Edit | ToolKind::Write => file_name(&subject).to_owned(),
        ToolKind::FindFiles | ToolKind::SearchText => format!(
            "{}{subject}{}",
            translator.translate(Text::QuoteOpen),
            translator.translate(Text::QuoteClose)
        ),
        ToolKind::Fetch => without_scheme(&subject).to_owned(),
        ToolKind::Run
        | ToolKind::SearchWeb
        | ToolKind::Delegate
        | ToolKind::Message
        | ToolKind::Skill
        | ToolKind::Other => subject,
    };
    Tool {
        glyph: glyph_of(tool.kind),
        label,
    }
}

pub(super) fn result(end: ToolEnd, translator: &impl Translator) -> String {
    let failure = match end {
        ToolEnd::Done(detail) => return measured(detail, translator),
        ToolEnd::Failed => Text::ToolFailed,
        ToolEnd::Refused => Text::ToolRefused,
        ToolEnd::Stopped => Text::ToolStopped,
    };
    translator.translate(failure).into_owned()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Summed {
    pub(super) cut: String,
    pub(super) kept: String,
}

impl Summed {
    pub(super) fn whole(line: String) -> Self {
        Self {
            cut: String::new(),
            kept: line,
        }
    }

    pub(super) fn as_aside(&self) -> Aside<'_> {
        Aside {
            cut: &self.cut,
            kept: &self.kept,
        }
    }
}

pub(super) fn aside(
    tool: &Tool,
    (result, elapsed): (&str, Duration),
    translator: &impl Translator,
) -> Option<Summed> {
    match tool.glyph {
        Glyph::Command => {
            let elapsed = seconds(elapsed, translator);
            Some(Summed {
                cut: format!("{COMMAND_MARK}{}", tool.label),
                kept: format!("{RESULT_GAP}{result}{DURATION_GAP}{elapsed}"),
            })
        }
        Glyph::Message => Some(Summed::whole(format!("{}{RESULT_GAP}{result}", tool.label))),
        _ => None,
    }
}

const fn glyph_of(kind: ToolKind) -> Glyph {
    match kind {
        ToolKind::Read => Glyph::Read,
        ToolKind::FindFiles | ToolKind::SearchText => Glyph::Search,
        ToolKind::Edit => Glyph::Edit,
        ToolKind::Write => Glyph::Create,
        ToolKind::Run => Glyph::Command,
        ToolKind::Delegate => Glyph::Agents,
        ToolKind::Fetch | ToolKind::SearchWeb => Glyph::Web,
        ToolKind::Message => Glyph::Message,
        ToolKind::Skill | ToolKind::Other => Glyph::Other,
    }
}

fn measured(detail: Detail, translator: &impl Translator) -> String {
    match detail {
        Detail::Nothing | Detail::Exit(0) => DONE.to_owned(),
        Detail::Exit(code) => format!("{FAILED_EXIT} {code}"),
        Detail::Changes { added, removed } => format!("+{added} −{removed}"),
        Detail::Lines(count) => format!("{count} {}", translator.translate(Text::GutterLines)),
        Detail::Files(count) | Detail::Matches(count) => format!("{FOUND}{count}"),
    }
}

fn one_row(subject: &str) -> String {
    let mut row = String::new();
    let mut characters = 0;
    for line in subject.split(LINE_ENDS) {
        if characters > SUBJECT_MOST_CHARACTERS {
            break;
        }
        let line = revealed_within(line, SUBJECT_MOST_CHARACTERS + 1);
        if line.trim_matches(SPACE).is_empty() {
            continue;
        }
        characters += line.chars().count();
        if row.is_empty() {
            row = line;
            continue;
        }
        row.push_str(LINE_BREAK_SHOWN);
        row.push_str(&line);
        characters += LINE_BREAK_SHOWN.chars().count();
    }
    truncated(&row, SUBJECT_MOST_CHARACTERS)
}

fn file_name(path: &str) -> &str {
    path.trim_end_matches(PATH_SEPARATOR)
        .rsplit(PATH_SEPARATOR)
        .next()
        .unwrap_or(path)
}

fn without_scheme(address: &str) -> &str {
    WEB_SCHEMES
        .iter()
        .find_map(|scheme| address.strip_prefix(scheme))
        .unwrap_or(address)
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/reply/tool.rs"]
mod tests;
