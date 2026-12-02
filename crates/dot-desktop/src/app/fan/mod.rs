use std::time::Instant;

use dot_api::Text;
use dot_transcript::to_f32;
use winit::keyboard::{Key, NamedKey};

use crate::app::{DesktopApp, Parts, Screen};
use crate::canvas::{Layout, Pointer, Scene};
use crate::conversation::Stage;
use crate::event::Keystroke;
use crate::fan::{Fan, Look, Opening, Outcome};

impl<P: Parts> DesktopApp<'_, P> {
    pub(super) fn press_right(&mut self, layout: &Layout, now: Instant) {
        if self.fan.take().is_some() {
            return;
        }
        let Some(at) = self.pointer().filter(|&at| self.may_open_fan(at, layout)) else {
            return;
        };
        let tuning = self.sessions.tuning();
        let conversation = &mut self.sessions.active_mut().conversation;
        let clearing = if conversation.is_live() {
            Some(Text::FanWaitForReply)
        } else if conversation.has_exchanges() {
            None
        } else {
            Some(Text::FanNothingToClear)
        };
        conversation.select_release(now);
        self.window.pressing = false;
        let opening = Opening {
            at,
            room: [layout.width(), layout.height()],
            scale: layout.scale(),
            model: tuning.model,
            effort: tuning.effort,
            clearing,
        };
        self.fan = Some(Fan::open(opening, now));
    }

    pub(super) fn release_right(&mut self, now: Instant) {
        if let Some(outcome) = self.fan.as_mut().map(Fan::release) {
            self.follow_fan(outcome, now);
        }
    }

    pub(super) fn press_fan(&mut self, now: Instant) -> bool {
        let Some(outcome) = self.fan.as_ref().map(Fan::press) else {
            return false;
        };
        self.follow_fan(outcome, now);
        true
    }

    pub(super) fn move_fan(&mut self, at: [f32; 2], now: Instant) -> bool {
        let Some(fan) = self.fan.as_mut() else {
            return false;
        };
        let outcome = fan.move_to(at, now);
        if outcome != Outcome::Kept {
            self.follow_fan(outcome, now);
        }
        true
    }

    pub(super) fn fan_key(&mut self, keystroke: &Keystroke) -> bool {
        if self.fan.is_none() {
            return false;
        }
        if keystroke.key == Key::Named(NamedKey::Escape) {
            self.fan = None;
        }
        true
    }

    pub(super) fn fan_over(&self, scene: &mut Scene, layout: &Layout, now: Instant) {
        let Some(fan) = self.fan.as_ref() else {
            return;
        };
        let look = Look {
            translator: self.translator,
            layout,
            exchanges: self.sessions.active().conversation.exchanges(),
        };
        let drawn = fan.draw(&look, now);
        scene.fade_around(Stage::of(layout).middle(), drawn.content, 1.0);
        scene.figures.extend(drawn.figures);
        scene.overlay.extend(drawn.overlay);
        scene.animating |= fan.is_moving(now);
    }

    pub(super) fn pointer_mark(&self, layout: &Layout, now: Instant) -> Option<Pointer> {
        if !self.window.focused {
            return None;
        }
        let cursor = self.window.cursor?;
        let chatting = self.screen == Screen::Chat;
        let conversation = &self.sessions.active().conversation;
        let browsing = self.skills_page.is_open();
        let over_text = chatting
            && !self.editing.is_open()
            && !self.settings_screen.is_open()
            && !browsing
            && conversation.is_over_text([to_f32(cursor.x), to_f32(cursor.y)], layout, now);
        let opened = self.fan.is_some();
        if over_text && !opened {
            return None;
        }
        let live = opened || browsing || (chatting && conversation.is_dragging());
        let scale = to_f32(self.window.scale_factor) * self.size();
        Some(Pointer::at(cursor, scale, live))
    }

    fn may_open_fan(&self, [x, y]: [f32; 2], layout: &Layout) -> bool {
        let stage = Stage::of(layout);
        let over_the_rail = stage
            .rail
            .is_some_and(|[left, right]| (left..right).contains(&x));
        self.screen == Screen::Chat
            && !self.settings_screen.is_open()
            && !self.skills_page.is_open()
            && !self.editing.is_open()
            && self.renaming.is_none()
            && !self.sessions.active().conversation.is_viewing_agent()
            && y < stage.floor
            && !over_the_rail
    }

    fn follow_fan(&mut self, outcome: Outcome, now: Instant) {
        match outcome {
            Outcome::Kept => return,
            Outcome::Closed => {}
            Outcome::Clear => {
                let opened = self.sessions.active_mut();
                opened.conversation.clear(now);
                opened.replies.clear();
            }
            Outcome::Model(_) | Outcome::Effort(_) => self.tune_from_fan(outcome, now),
            Outcome::Skills => {
                self.fan = None;
                self.open_skills(now);
                return;
            }
        }
        self.fan = None;
    }

    fn tune_from_fan(&mut self, outcome: Outcome, now: Instant) {
        let shown = self.sessions.tuning();
        self.settings.tuning.model = shown.model;
        self.settings.tuning.effort = shown.effort;
        let before = self.settings;
        let tuned = Some((self.sessions.active().key, now));
        match outcome {
            Outcome::Model(model) => {
                self.settings.tuning.model = model;
                self.model_tuned = tuned;
            }
            Outcome::Effort(effort) => {
                self.settings.tuning.effort = effort;
                self.effort_tuned = tuned;
            }
            Outcome::Kept | Outcome::Closed | Outcome::Clear | Outcome::Skills => return,
        }
        self.apply(&before, now);
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/app/fan/mod.rs"]
mod tests;
