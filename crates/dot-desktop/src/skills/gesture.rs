use winit::keyboard::{Key, NamedKey};

use crate::event::Keystroke;
use crate::skills::SkillsPage;
use crate::skills::board::{Board, Part};

const STAR: &str = "*";
const FAVORITE_KEY: &str = "f";
const DRAG_START: f32 = 6.0;
const WHEEL_STEP: f32 = 40.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Held {
    Candidate(String),
    Loaded(String),
    Conversation,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Drag {
    pub(crate) held: Held,
    pub(crate) from: [f32; 2],
    pub(crate) moved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Nothing,
    Load(String),
    Unload(String),
    Star(String),
    Forget,
    LastExchange,
    Close,
}

impl SkillsPage {
    pub(crate) fn key(
        &mut self,
        keystroke: &Keystroke,
        (board, loaded): (&Board<'_>, &[String]),
    ) -> Outcome {
        let selected = board
            .candidates
            .get(self.index)
            .map(|candidate| candidate.entry.name.clone());
        match &keystroke.key {
            Key::Named(NamedKey::Escape) => return Outcome::Close,
            Key::Named(NamedKey::Enter) => return selected.map_or(Outcome::Nothing, Outcome::Load),
            Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp) => {
                let down = keystroke.key == Key::Named(NamedKey::ArrowDown);
                let last = board.candidates.len().saturating_sub(1);
                self.index = if down {
                    (self.index + 1).min(last)
                } else {
                    self.index.saturating_sub(1)
                };
                self.keep_in_sight(board);
                return Outcome::Nothing;
            }
            Key::Named(NamedKey::Backspace) if self.filter.is_empty() => {
                return loaded
                    .last()
                    .cloned()
                    .map_or(Outcome::Nothing, Outcome::Unload);
            }
            Key::Named(NamedKey::Backspace) => {
                self.filter.pop();
            }
            Key::Character(character)
                if keystroke.modifiers.super_key() && character == FAVORITE_KEY =>
            {
                return selected.map_or(Outcome::Nothing, Outcome::Star);
            }
            _ => {
                let typed = keystroke
                    .text
                    .as_deref()
                    .filter(|_| {
                        !keystroke.modifiers.super_key() && !keystroke.modifiers.control_key()
                    })
                    .filter(|text| !text.chars().any(char::is_control));
                let Some(typed) = typed else {
                    return Outcome::Nothing;
                };
                if typed == STAR {
                    return selected.map_or(Outcome::Nothing, Outcome::Star);
                }
                self.filter.push_str(typed);
            }
        }
        self.index = 0;
        self.scroll = 0;
        Outcome::Nothing
    }

    pub(crate) fn press(
        &mut self,
        at: [f32; 2],
        shift: bool,
        (board, loaded): (&Board<'_>, &[String]),
    ) -> Outcome {
        if let Some(block) = board.block_at(at) {
            let held = match block.part {
                Part::System => return Outcome::Nothing,
                Part::Conversation => Held::Conversation,
                Part::Skill(index) => match loaded.get(index) {
                    Some(name) => Held::Loaded(name.clone()),
                    None => return Outcome::Nothing,
                },
            };
            self.drag = Some(Drag {
                held,
                from: at,
                moved: false,
            });
            return Outcome::Nothing;
        }
        let Some(row) = board.row_at(at) else {
            return Outcome::Nothing;
        };
        self.index = row.item;
        let name = board.candidates[row.item].entry.name.clone();
        if shift || board.is_on_star(at) {
            return Outcome::Star(name);
        }
        self.drag = Some(Drag {
            held: Held::Candidate(name),
            from: at,
            moved: false,
        });
        Outcome::Nothing
    }

    pub(crate) fn move_to(&mut self, at: [f32; 2], board: &Board<'_>) {
        if let Some(drag) = &mut self.drag {
            let [across, down] = [at[0] - drag.from[0], at[1] - drag.from[1]];
            if across.hypot(down) > board.frame.points(DRAG_START) {
                drag.moved = true;
            }
            return;
        }
        if let Some(row) = board.row_at(at) {
            self.index = row.item;
        }
    }

    pub(crate) fn release(&mut self, at: [f32; 2], (board, busy): (&Board<'_>, bool)) -> Outcome {
        let Some(drag) = self.drag.take() else {
            return Outcome::Nothing;
        };
        let inside = board.holds_in_map(at);
        match drag.held {
            Held::Candidate(name) if !drag.moved || inside => Outcome::Load(name),
            Held::Loaded(name) if !drag.moved || !inside => Outcome::Unload(name),
            Held::Conversation if !drag.moved => Outcome::LastExchange,
            Held::Conversation if !inside && !busy => Outcome::Forget,
            Held::Candidate(_) | Held::Loaded(_) | Held::Conversation => Outcome::Nothing,
        }
    }

    pub(crate) fn wheel(&mut self, pixels: f32, count: usize) {
        self.wheeled += pixels;
        while self.wheeled.abs() >= WHEEL_STEP {
            let down = self.wheeled > 0.0;
            self.wheeled -= WHEEL_STEP.copysign(self.wheeled);
            self.scroll = if down {
                (self.scroll + 1).min(count.saturating_sub(1))
            } else {
                self.scroll.saturating_sub(1)
            };
        }
    }

    pub(crate) fn settle(&mut self, board: &Board<'_>) {
        self.index = self.index.min(board.candidates.len().saturating_sub(1));
        self.scroll = self.scroll.min(board.candidates.len().saturating_sub(1));
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/skills/gesture.rs"]
mod tests;
