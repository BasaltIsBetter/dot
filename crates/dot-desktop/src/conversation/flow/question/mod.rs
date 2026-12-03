mod view;

use std::borrow::Cow;
use std::time::{Duration, Instant};

use dot_api::{Permission, Text, Translator};
use winit::keyboard::{Key, ModifiersState, NamedKey};

use self::view::SubjectView;
use crate::conversation::flow::reveal::revealed;
use crate::conversation::stage::{rows_in_sight, within_columns};
use crate::reply::Answer;
use dot_transcript::TextWidth;
use dot_transcript::truncated;
use dot_transcript::wrap;
use dot_transcript::{Ink, Line, Placed, Span};
use dot_transcript::{MARKER, TEXT_INDENT};

const ANSWER_GUARD: Duration = Duration::from_millis(300);
const KEY_GAP: &str = "   ";
const ROWS_ABOVE: &str = "↑";
const ROWS_BELOW: &str = "↓";
const MARKER_INK: Ink = Ink::Live;
const QUESTION_INK: Ink = Ink::Secondary;
const SUBJECT_INK: Ink = Ink::Full;
const KEYS_INK: Ink = Ink::Receding;
const ROWS_AROUND_THE_SUBJECT: usize = 2;

#[derive(Debug)]
pub(crate) struct Question {
    wording: String,
    subject: String,
    keys: Keys,
    view: SubjectView,
    width: TextWidth,
    asked_at: Instant,
}

#[derive(Debug)]
struct Keys {
    allow: String,
    deny: String,
    always: Option<String>,
}

impl Question {
    pub(crate) fn new(
        permission: &Permission,
        width: TextWidth,
        now: Instant,
        translator: &impl Translator,
    ) -> Self {
        let action = &permission.action;
        let translated = |text| translator.translate(text).into_owned();
        let keys = Keys {
            allow: translated(Text::PermissionAllow),
            deny: translated(Text::PermissionDeny),
            always: action.grant().map(|grant| translated(grant.text())),
        };
        let subject = revealed(&action.subject());
        Self {
            wording: translated(action.text()),
            view: SubjectView::new(wrap(&subject, width.columns()), now),
            subject,
            keys,
            width,
            asked_at: now,
        }
    }

    pub(crate) const fn asked_at(&self) -> Instant {
        self.asked_at
    }

    pub(crate) fn rows(&self) -> usize {
        self.view.shown().len() + ROWS_AROUND_THE_SUBJECT
    }

    pub(crate) fn fit_to(&mut self, rows_in_view: usize) {
        let room = rows_in_view.saturating_sub(ROWS_AROUND_THE_SUBJECT).max(1);
        self.view.fit_to(room);
    }

    pub(crate) fn rewrap_to(&mut self, width: TextWidth) {
        if self.width == width {
            return;
        }
        self.width = width;
        self.view.rewrap(wrap(&self.subject, width.columns()));
    }

    pub(crate) fn answer_to(
        &mut self,
        key: &Key,
        modifiers: ModifiersState,
        now: Instant,
    ) -> Option<Answer> {
        if now.saturating_duration_since(self.asked_at) < ANSWER_GUARD {
            return None;
        }
        if modifiers.super_key() || modifiers.control_key() || modifiers.alt_key() {
            return None;
        }
        let once = !modifiers.shift_key() && self.may_answer(now);
        match key {
            Key::Named(NamedKey::ArrowDown | NamedKey::PageDown) => {
                self.view.page_down(now);
                None
            }
            Key::Named(NamedKey::ArrowUp | NamedKey::PageUp) => {
                self.view.page_up(now);
                None
            }
            Key::Named(NamedKey::Enter) if once => Some(Answer::Allow),
            Key::Named(NamedKey::Tab) if once && self.keys.always.is_some() => Some(Answer::Always),
            Key::Named(NamedKey::Escape) => Some(Answer::Deny),
            _ => None,
        }
    }

    pub(crate) fn lines(
        &self,
        top_of: impl Fn(usize) -> f32,
        (row, height): (f32, f32),
        translator: &impl Translator,
    ) -> Vec<Placed> {
        rows_in_sight(self.rows(), &top_of, row, height)
            .map(|row| Placed {
                top: top_of(row),
                line: self.row_line(row, translator),
                clip: None,
            })
            .collect()
    }

    fn may_answer(&self, now: Instant) -> bool {
        let still_for = now.saturating_duration_since(self.view.moved_at());
        self.view.is_seen_whole() && still_for >= ANSWER_GUARD
    }

    fn row_line(&self, row: usize, translator: &impl Translator) -> Line {
        let columns = self.width.columns();
        if row == 0 {
            let wording = truncated(&self.wording, columns);
            return Line::new(
                0,
                vec![
                    Span::new(MARKER, MARKER_INK),
                    Span::new(wording, QUESTION_INK),
                ],
            );
        }
        let (text, ink) = match self.view.shown().get(row - 1) {
            Some(range) => (
                within_columns(&self.subject[range.clone()], columns).to_owned(),
                SUBJECT_INK,
            ),
            None => (truncated(&self.keys_row(translator), columns), KEYS_INK),
        };
        Line::new(TEXT_INDENT, vec![Span::new(text, ink)])
    }

    fn keys_row(&self, translator: &impl Translator) -> String {
        let hidden = [
            (ROWS_ABOVE, self.view.hidden_above()),
            (ROWS_BELOW, self.view.hidden_below()),
        ];
        let mut keys: Vec<Cow<'_, str>> = hidden
            .into_iter()
            .filter(|&(_, count)| count > 0)
            .map(|(arrow, count)| Cow::Owned(hidden_rows(arrow, count, translator)))
            .collect();
        let seen_whole = self.view.is_seen_whole();
        if seen_whole {
            keys.push(Cow::Borrowed(&self.keys.allow));
        }
        keys.push(Cow::Borrowed(&self.keys.deny));
        if seen_whole && let Some(always) = &self.keys.always {
            keys.push(Cow::Borrowed(always));
        }
        keys.join(KEY_GAP)
    }
}

fn hidden_rows(arrow: &str, count: usize, translator: &impl Translator) -> String {
    let lines = translator.count(Text::ToolLines, u64::try_from(count).unwrap_or(u64::MAX));
    format!("{arrow} {count} {lines}")
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/question/mod.rs"]
mod tests;
