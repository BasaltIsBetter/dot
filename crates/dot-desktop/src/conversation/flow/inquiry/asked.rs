use dot_api::{Answer, Choice, Question};

use crate::conversation::flow::reveal::revealed;
use dot_transcript::{NEW_LINE, normalized, truncated};

const LONGEST_HEADER: usize = 24;
const LONGEST_TEXT: usize = 600;
const LONGEST_DETAILS: usize = 2_000;
const LONGEST_LABEL: usize = 200;
const LONGEST_HINT: usize = 400;
const LONGEST_PREVIEW_LINE: usize = 200;
const MOST_PREVIEW_LINES: usize = 40;
const LONGEST_OWN_WORDS: usize = 1_000;
const RECOMMENDED_STEMS: [&str; 3] = ["recommend", "recommand", "recomend"];
const OPENING: char = '(';
const CLOSING: char = ')';
const SPACE: char = ' ';

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Asked {
    pub(super) header: String,
    pub(super) text: String,
    pub(super) details: String,
    pub(super) choices: Vec<Offered>,
    pub(super) several: bool,
    pub(super) picked: Vec<usize>,
    pub(super) own: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Offered {
    pub(super) label: String,
    pub(super) hint: String,
    pub(super) preview: Vec<String>,
    pub(super) recommended: bool,
}

impl Asked {
    pub(super) fn of(question: &Question) -> Self {
        Self {
            header: one_row(&question.header, LONGEST_HEADER),
            text: shown(&question.text, LONGEST_TEXT),
            details: shown(&question.details, LONGEST_DETAILS),
            choices: question.choices.iter().map(Offered::of).collect(),
            several: question.several,
            picked: Vec::new(),
            own: String::new(),
        }
    }

    pub(super) fn options(&self) -> usize {
        self.choices.len() + if self.several { 2 } else { 1 }
    }

    pub(super) const fn own_option(&self) -> usize {
        self.choices.len()
    }

    pub(super) fn is_own(&self, option: usize) -> bool {
        option == self.own_option()
    }

    pub(super) fn is_next(&self, option: usize) -> bool {
        self.several && option == self.own_option() + 1
    }

    pub(super) fn is_answered(&self) -> bool {
        !self.picked.is_empty() || !self.own.is_empty()
    }

    pub(super) fn pick(&mut self, option: usize) {
        if option >= self.choices.len() {
            return;
        }
        if !self.several {
            self.picked = vec![option];
            self.own.clear();
            return;
        }
        if let Some(at) = self.picked.iter().position(|&picked| picked == option) {
            self.picked.remove(at);
            return;
        }
        self.picked.push(option);
        self.picked.sort_unstable();
    }

    pub(super) fn write(&mut self, typed: &str) {
        let room = LONGEST_OWN_WORDS.saturating_sub(self.own.chars().count());
        let typed = typed
            .chars()
            .map(|character| {
                if character == NEW_LINE {
                    SPACE
                } else {
                    character
                }
            })
            .filter(|character| !character.is_control());
        self.own
            .extend(revealed(&typed.collect::<String>()).chars().take(room));
        if !self.several && !self.own.is_empty() {
            self.picked.clear();
        }
    }

    pub(super) fn erase(&mut self) {
        self.own.pop();
    }

    pub(super) fn answer(&self) -> Answer {
        Answer {
            picked: self.picked.clone(),
            own: self.own.clone(),
        }
    }

    pub(super) fn has_previews(&self) -> bool {
        self.choices.iter().any(|choice| !choice.preview.is_empty())
    }
}

impl Offered {
    fn of(choice: &Choice) -> Self {
        let label = one_row(&choice.label, LONGEST_LABEL);
        let (label, recommended) = match without_recommendation(&label) {
            Some(bare) => (bare.to_owned(), true),
            None => (label, false),
        };
        let preview = shown(&choice.preview, usize::MAX);
        let preview = if preview.trim().is_empty() {
            Vec::new()
        } else {
            preview
                .lines()
                .take(MOST_PREVIEW_LINES)
                .map(|line| truncated(line.trim_end(), LONGEST_PREVIEW_LINE))
                .collect()
        };
        Self {
            label,
            hint: one_row(&choice.hint, LONGEST_HINT),
            preview,
            recommended,
        }
    }
}

fn without_recommendation(label: &str) -> Option<&str> {
    let trimmed = label.trim_end();
    let inside = trimmed.strip_suffix(CLOSING)?;
    let open = inside.rfind(OPENING)?;
    let tag = inside[open + OPENING.len_utf8()..].trim().to_lowercase();
    let bare = inside[..open].trim_end();
    let recommends = RECOMMENDED_STEMS.iter().any(|stem| tag.starts_with(stem));
    (recommends && !bare.is_empty()).then_some(bare)
}

fn shown(text: &str, longest: usize) -> String {
    let text = text.trim();
    let cut = truncated(text, longest);
    revealed(&normalized(&cut, longest))
}

fn one_row(text: &str, longest: usize) -> String {
    let flat: String = shown(text, longest)
        .chars()
        .map(|character| {
            if character == NEW_LINE {
                SPACE
            } else {
                character
            }
        })
        .collect();
    flat
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/inquiry/asked.rs"]
mod tests;
