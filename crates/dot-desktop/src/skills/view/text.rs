use dot_api::{Text, Translator};
use dot_transcript::{Ink, Span};

use crate::skills::board::{Block, Part};
use crate::skills::gesture::{Drag, Held};
use crate::skills::stock::Entry;
use crate::skills::view::Facts;

const THOUSAND: u64 = 1_000;
const MILLION: u64 = 1_000_000;
const TENTHS: u64 = 10;
const SEPARATOR: &str = " · ";
const UNKNOWN: &str = "–––";
pub(super) const TITLE_GLYPH: &str = "◈";

pub(super) fn tokens(count: u64) -> String {
    if count < THOUSAND {
        return count.to_string();
    }
    if count < MILLION {
        return format!("{}k", (count + THOUSAND / 2) / THOUSAND);
    }
    let tenths = (count + MILLION / TENTHS / 2) / (MILLION / TENTHS);
    format!("{}.{}M", tenths / TENTHS, tenths % TENTHS)
}

pub(super) fn quiet(text: impl Into<String>) -> Span {
    Span::new(text, Ink::Faint)
}

pub(super) fn bold(text: impl Into<String>) -> Span {
    Span::new(text, Ink::Full)
}

pub(super) fn typed(text: impl Into<String>) -> Span {
    Span::new(text, Ink::Live)
}

pub(super) fn name_spans(entry: Option<&Entry>, name: &str, [stem, rest]: [Ink; 2]) -> Vec<Span> {
    let Some(entry) = entry else {
        return vec![Span::new(name, rest)];
    };
    let split = entry
        .shown
        .char_indices()
        .nth(entry.shared)
        .map_or(entry.shown.len(), |(at, _)| at);
    let (shared, own) = entry.shown.split_at(split);
    [Span::new(shared, stem), Span::new(own, rest)]
        .into_iter()
        .filter(|span| !span.text.is_empty())
        .collect()
}

pub(crate) fn summary(facts: &Facts<'_>, translator: &impl Translator) -> String {
    let loaded = facts.skills.loaded().len();
    let count = translator.count(Text::SkillsLoaded, as_count(loaded));
    let cost = translator.with(Text::SkillsPerRequest, &tokens(facts.skills.tokens()));
    format!("{count}{SEPARATOR}{cost}")
}

pub(super) fn title(facts: &Facts<'_>, translator: &impl Translator) -> Vec<Span> {
    let summary = summary(facts, translator);
    let Some(catalog) = facts.skills.catalog() else {
        return vec![Span::new(summary, Ink::Receding)];
    };
    let offered = translator.count(Text::SkillsInCatalog, as_count(catalog.entries().len()));
    vec![Span::new(
        format!("{summary}{SEPARATOR}{offered}"),
        Ink::Receding,
    )]
}

pub(super) fn readout(
    facts: &Facts<'_>,
    (hovered, drag, inside): (Option<&Block>, Option<&Drag>, bool),
    translator: &impl Translator,
) -> Vec<Span> {
    if let Some(drag) = drag.filter(|drag| drag.moved) {
        return dragged(facts, drag, inside, translator);
    }
    if let Some(block) = hovered {
        return hint(facts, block, translator);
    }
    let used = if facts.context.used == 0 {
        UNKNOWN.to_owned()
    } else {
        tokens(facts.context.used)
    };
    let window = translator.with(Text::SkillsUsedOf, &tokens(facts.context.window));
    let note = translator.translate(Text::SkillsAreaNote);
    vec![bold(used), quiet(format!(" {window}{SEPARATOR}{note}"))]
}

fn dragged(
    facts: &Facts<'_>,
    drag: &Drag,
    inside: bool,
    translator: &impl Translator,
) -> Vec<Span> {
    match &drag.held {
        Held::Conversation if facts.busy => {
            let conversation = translator.translate(Text::SkillsConversation);
            let waiting = translator.translate(Text::SkillsWaitToForget);
            vec![quiet(format!("{conversation}{SEPARATOR}{waiting}"))]
        }
        Held::Conversation if !inside => {
            let forget = translator.translate(Text::SkillsDropToForget);
            let exchanges = translator.count(Text::SkillsExchanges, facts.exchanges);
            let tokens = tokens(facts.context.used.saturating_sub(facts.context.base));
            vec![typed(format!(
                "{forget}{SEPARATOR}{exchanges}{SEPARATOR}−{tokens}"
            ))]
        }
        Held::Loaded(name) if !inside => {
            vec![typed(
                translator.with(Text::SkillsDropToUnload, name).into_owned(),
            )]
        }
        Held::Candidate(name) if inside => {
            let cost = facts
                .skills
                .catalog()
                .and_then(|catalog| catalog.entry(name))
                .map_or(0, |entry| entry.tokens);
            let load = translator.with(Text::SkillsDropToLoad, name);
            vec![typed(format!("{load}{SEPARATOR}+{}", tokens(cost)))]
        }
        Held::Candidate(_) => vec![quiet(translator.translate(Text::SkillsDragIntoMapToLoad))],
        Held::Conversation | Held::Loaded(_) => Vec::new(),
    }
}

fn hint(facts: &Facts<'_>, block: &Block, translator: &impl Translator) -> Vec<Span> {
    let counted = translator.translate(Text::SkillsTokens);
    let amount = |count: u64| [bold(tokens(count)), quiet(format!(" {counted}{SEPARATOR}"))];
    let click = translator.translate(Text::SkillsClick);
    match block.part {
        Part::System => {
            let system = translator.translate(Text::SkillsSystem);
            let mut spans = vec![quiet(format!("{system}{SEPARATOR}"))];
            spans.extend(amount(block.tokens));
            spans.push(quiet(translator.translate(Text::SkillsAlwaysThere)));
            spans
        }
        Part::Skill(index) => {
            let name = facts.skills.loaded().get(index).map_or("", String::as_str);
            let entry = facts
                .skills
                .catalog()
                .and_then(|catalog| catalog.entry(name));
            let mut spans = name_spans(entry, name, [Ink::Faint, Ink::Faint]);
            spans.push(quiet(SEPARATOR));
            spans.extend(amount(block.tokens));
            spans.push(bold(click));
            spans.push(quiet(format!(
                " {}",
                translator.translate(Text::SkillsOrDragOutUnloads)
            )));
            spans
        }
        Part::Conversation => {
            let conversation = translator.translate(Text::SkillsConversation);
            let exchanges = translator.count(Text::SkillsExchanges, facts.exchanges);
            let mut spans = vec![quiet(format!(
                "{conversation}{SEPARATOR}{exchanges}{SEPARATOR}"
            ))];
            spans.extend(amount(block.tokens));
            spans.push(bold(click));
            let last = translator.translate(Text::SkillsGoesToLastExchange);
            spans.push(quiet(format!(" {last}{SEPARATOR}")));
            spans.push(bold(translator.translate(Text::SkillsDragOut)));
            spans.push(quiet(format!(
                " {}",
                translator.translate(Text::SkillsForgetsItAll)
            )));
            spans
        }
    }
}

pub(super) fn as_count(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/view/text.rs"]
mod tests;
