mod alert;

use std::ffi::OsStr;
use std::path::Path;
use std::time::Instant;

use dot_api::{Text, Translator};

use crate::app::Parts;
use crate::sessions::WindowSession;
use crate::sessions::identity::NameField;
use dot_transcript::{Ink, Measures, Palette, SPARK_COLUMNS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Asking(Instant),
    Writing,
    Paused,
    Unread(Instant),
    Idle,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Card {
    pub(crate) name: String,
    pub(crate) here: bool,
    pub(crate) state: State,
    pub(crate) foot: Foot,
    pub(crate) field: Option<NameField>,
    pub(crate) name_tint: Option<[u8; 3]>,
    pub(crate) colour: Ink,
    pub(crate) states: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CardLook<'a> {
    pub(crate) renaming: Option<&'a NameField>,
    pub(crate) states: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Foot {
    pub(crate) rate: Option<u64>,
    pub(crate) rates: [u16; SPARK_COLUMNS],
}

impl Foot {
    pub(crate) const EMPTY: Self = Self {
        rate: None,
        rates: [0; SPARK_COLUMNS],
    };
}

impl Card {
    pub(crate) fn of<P: Parts>(
        opened: &WindowSession<P>,
        here: bool,
        look: CardLook<'_>,
        now: Instant,
        translator: &impl Translator,
    ) -> Self {
        let conversation = &opened.conversation;
        let waiting = conversation.waiting_since().filter(|_| !here);
        let state = if let Some(since) = waiting {
            State::Asking(since)
        } else if conversation.is_paused() {
            State::Paused
        } else if conversation.is_live() {
            State::Writing
        } else if let Some(since) = opened.unread {
            State::Unread(since)
        } else {
            State::Idle
        };
        let heat = opened.identity.name_heat(now);
        let own = Palette {
            live: opened.identity.hue.rgb(),
        };
        Self {
            name: shown_name(opened, translator),
            here,
            state,
            foot: conversation
                .measures(now)
                .map_or(Foot::EMPTY, |measures: Measures| Foot {
                    rate: measures.rate,
                    rates: measures.spark.rates,
                }),
            field: look
                .renaming
                .filter(|field| field.key == opened.key)
                .cloned(),
            name_tint: (heat > 0).then(|| own.shade(Ink::Full, heat, u8::MAX)),
            colour: Ink::Rgb(own.live),
            states: look.states,
        }
    }
}

pub(crate) fn shown_name<P: Parts>(
    opened: &WindowSession<P>,
    translator: &impl Translator,
) -> String {
    let project = opened
        .folder
        .as_deref()
        .and_then(Path::file_name)
        .and_then(OsStr::to_str);
    opened
        .identity
        .name
        .clone()
        .unwrap_or_else(|| name_of(opened.number, project, translator))
}

fn name_of(number: u64, project: Option<&str>, translator: &impl Translator) -> String {
    match project.filter(|project| number == 1 && !project.is_empty()) {
        Some(project) => project.to_owned(),
        None => translator
            .with(Text::SessionName, &number.to_string())
            .into_owned(),
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sessions/card/mod.rs"]
mod tests;
