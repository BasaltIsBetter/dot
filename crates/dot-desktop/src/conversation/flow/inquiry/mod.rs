mod asked;
mod body;
mod rows;

use std::time::{Duration, Instant};

use dot_api::{Answers, Questions, Translator};
use winit::keyboard::{Key, ModifiersState, NamedKey};

use self::asked::Asked;
use self::rows::{Laid, Words};
use dot_transcript::TextWidth;

const ANSWER_GUARD: Duration = Duration::from_millis(300);
const KEYS: &str = "abcdefgh";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Focus {
    question: usize,
    option: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Question(usize),
    Option(usize),
}

#[derive(Debug)]
pub(crate) struct Inquiry {
    asked: Vec<Asked>,
    words: Words,
    focus: Focus,
    asked_at: Instant,
    arrived_at: Instant,
    shown_at: Instant,
    missing_shown: bool,
    width: TextWidth,
    laid: Laid,
}

impl Inquiry {
    pub(crate) fn new(
        questions: &Questions,
        width: TextWidth,
        now: Instant,
        translator: &impl Translator,
    ) -> Option<Self> {
        let asked: Vec<Asked> = questions.asked.iter().map(Asked::of).collect();
        if asked.is_empty() {
            return None;
        }
        let words = Words::new(asked.len(), translator);
        let mut inquiry = Self {
            asked,
            words,
            focus: Focus::default(),
            asked_at: now,
            arrived_at: now,
            shown_at: now,
            missing_shown: false,
            width,
            laid: Laid::default(),
        };
        inquiry.lay_out();
        Some(inquiry)
    }

    pub(crate) const fn asked_at(&self) -> Instant {
        self.asked_at
    }

    pub(crate) fn show_from(&mut self, now: Instant) {
        self.arrive(now);
    }

    pub(crate) fn arrive(&mut self, now: Instant) {
        self.arrived_at = now;
        self.shown_at = now;
    }

    pub(crate) fn rewrap_to(&mut self, width: TextWidth) {
        if self.width != width {
            self.width = width;
            self.lay_out();
        }
    }

    pub(crate) fn key(
        &mut self,
        key: &Key,
        text: Option<&str>,
        modifiers: ModifiersState,
        now: Instant,
    ) -> Option<Answers> {
        if now.saturating_duration_since(self.arrived_at) < ANSWER_GUARD {
            return None;
        }
        let answers = self.react(key, text, modifiers, now);
        self.lay_out();
        answers
    }

    pub(crate) fn type_text(&mut self, text: &str) {
        if self.is_writing() {
            self.current_mut().write(text);
            self.lay_out();
        }
    }

    pub(crate) fn press(&mut self, row: usize, now: Instant) -> Option<Answers> {
        if now.saturating_duration_since(self.arrived_at) < ANSWER_GUARD {
            return None;
        }
        let answers = match self.laid.rows.get(row)?.target? {
            Target::Question(question) => {
                self.show(question, now);
                None
            }
            Target::Option(option) => {
                self.focus.option = option;
                self.enter(now)
            }
        };
        self.lay_out();
        answers
    }

    pub(crate) fn is_writing(&self) -> bool {
        self.current().is_own(self.focus.option)
    }

    fn react(
        &mut self,
        key: &Key,
        text: Option<&str>,
        modifiers: ModifiersState,
        now: Instant,
    ) -> Option<Answers> {
        let command = modifiers.super_key() || modifiers.control_key();
        let shift = modifiers.shift_key();
        let writing = self.is_writing();
        match key {
            Key::Named(NamedKey::Enter) if command => return self.send(),
            _ if command => {}
            Key::Named(NamedKey::Enter) if !shift => return self.enter(now),
            Key::Named(NamedKey::Escape) => return Some(Answers::Closed),
            Key::Named(NamedKey::ArrowDown) => self.move_focus(1),
            Key::Named(NamedKey::ArrowUp) => self.move_focus(-1),
            Key::Named(NamedKey::ArrowRight) if !writing => self.jump(1, now),
            Key::Named(NamedKey::ArrowLeft) if !writing => self.jump(-1, now),
            Key::Named(NamedKey::Tab) => self.jump(if shift { -1 } else { 1 }, now),
            Key::Named(NamedKey::Backspace) if writing => self.current_mut().erase(),
            _ if writing => {
                if let Some(text) = text {
                    self.current_mut().write(text);
                }
            }
            Key::Named(NamedKey::Space) => {
                let option = self.focus.option;
                self.current_mut().pick(option);
            }
            Key::Character(typed) => return self.shortcut(typed, now),
            _ => {}
        }
        None
    }

    fn shortcut(&mut self, typed: &str, now: Instant) -> Option<Answers> {
        let lowered = typed.to_lowercase();
        let choices = self.current().choices.len();
        if let Some(option) = KEYS.find(lowered.as_str()).filter(|&at| at < choices)
            && lowered.chars().count() == 1
        {
            self.focus.option = option;
            self.current_mut().pick(option);
            return if self.current().several {
                None
            } else {
                self.advance(now)
            };
        }
        let number = typed.parse::<usize>().ok()?;
        if (1..=self.asked.len()).contains(&number) {
            self.show(number - 1, now);
        }
        None
    }

    fn enter(&mut self, now: Instant) -> Option<Answers> {
        let option = self.focus.option;
        let current = self.current();
        let ready = if current.is_own(option) {
            Some(!current.own.is_empty())
        } else if current.is_next(option) {
            Some(current.is_answered())
        } else {
            None
        };
        if let Some(ready) = ready {
            return if ready { self.advance(now) } else { None };
        }
        self.current_mut().pick(option);
        if self.current().several {
            return None;
        }
        self.advance(now)
    }

    fn advance(&mut self, now: Instant) -> Option<Answers> {
        if self.asked.iter().all(Asked::is_answered) {
            return self.send();
        }
        let count = self.asked.len();
        let unanswered = |at: &usize| !self.asked[*at].is_answered();
        let after = self.focus.question + 1;
        let next = (after..count)
            .find(unanswered)
            .or_else(|| (0..count).find(unanswered));
        if let Some(question) = next {
            self.show(question, now);
        }
        None
    }

    fn send(&mut self) -> Option<Answers> {
        if let Some(missing) = self.asked.iter().position(|asked| !asked.is_answered()) {
            self.focus = Focus {
                question: missing,
                option: 0,
            };
            self.missing_shown = true;
            return None;
        }
        Some(Answers::Given(
            self.asked.iter().map(Asked::answer).collect(),
        ))
    }

    fn move_focus(&mut self, step: isize) {
        let last = self.current().options().saturating_sub(1);
        self.focus.option = self.focus.option.saturating_add_signed(step).min(last);
    }

    fn jump(&mut self, step: isize, now: Instant) {
        let target = self.focus.question.saturating_add_signed(step);
        self.show(target, now);
    }

    fn show(&mut self, question: usize, now: Instant) {
        let bounded = question.min(self.asked.len().saturating_sub(1));
        if bounded == self.focus.question {
            return;
        }
        self.focus = Focus {
            question: bounded,
            option: 0,
        };
        self.shown_at = now;
    }

    fn current(&self) -> &Asked {
        &self.asked[self.focus.question]
    }

    fn current_mut(&mut self) -> &mut Asked {
        &mut self.asked[self.focus.question]
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/inquiry/mod.rs"]
mod tests;
