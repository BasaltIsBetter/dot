use std::time::Instant;

use dot_api::Text;
use dot_transcript::to_f32;
use winit::keyboard::{Key, NamedKey};

use crate::app::{DesktopApp, Parts, Screen};
use crate::canvas::{Layout, Pointer, Scene};
use crate::conversation::Stage;
use crate::event::Keystroke;
use crate::fan::{Fan, Look, Opening, Outcome};
use crate::sound::Cue;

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
        self.heeded.sector = None;
        self.heeded.dial = None;
        self.heeded.clearing = false;
        self.cue_at(Cue::KnobGrab, at[0], now);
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
        self.hear_the_fan(at[0], now);
        if outcome != Outcome::Kept {
            self.follow_fan(outcome, now);
        }
        true
    }

    pub(super) fn fan_key(&mut self, keystroke: &Keystroke, now: Instant) -> bool {
        if self.fan.is_none() {
            return false;
        }
        if keystroke.key == Key::Named(NamedKey::Escape) {
            self.fan = None;
            self.cue(Cue::KnobRelease, now);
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
        if self.fan.as_ref().is_some_and(Fan::shows_a_scale) {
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
            Outcome::Closed => {
                self.cue(Cue::KnobRelease, now);
            }
            Outcome::Clear => {
                let opened = self.sessions.active_mut();
                opened.conversation.clear(now);
                opened.replies.clear();
                self.cue(Cue::Remove, now);
            }
            Outcome::Model(_) | Outcome::Effort(_) => {
                self.cue(Cue::KnobRelease, now);
                self.tune_from_fan(outcome, now);
            }
            Outcome::Skills => {
                self.cue(Cue::Take, now);
                self.fan = None;
                self.open_skills(now);
                return;
            }
        }
        self.fan = None;
    }

    fn hear_the_fan(&mut self, x: f32, now: Instant) {
        let Some(fan) = self.fan.as_ref() else {
            return;
        };
        let (pointed, dialled, clearing) = (fan.pointed(), fan.dialled(), fan.is_clearing());
        if clearing && !self.heeded.clearing {
            let exchanges = self.sessions.active().conversation.exchanges();
            let steps = u32::try_from(exchanges).unwrap_or(u32::MAX).max(1);
            self.cue_at(Cue::Ruler { step: steps, steps }, x, now);
        }
        self.heeded.clearing = clearing;
        if let Some(index) = pointed.filter(|_| pointed != self.heeded.sector) {
            self.cue_at(Cue::Candidate { index }, x, now);
        }
        self.heeded.sector = pointed;
        let visual = dialled.map(|(visual, _)| visual);
        match (dialled, self.heeded.dial) {
            (Some(_), None) => {
                self.cue_at(Cue::Take, x, now);
            }
            (Some((visual, count)), Some(heard)) if visual != heard => {
                let last = count.saturating_sub(1).max(1);
                let fraction = dot_transcript::rows(visual) / dot_transcript::rows(last);
                let is_major = visual == 0 || visual == last;
                self.cue_at(Cue::Graduation { fraction, is_major }, x, now);
            }
            _ => {}
        }
        self.heeded.dial = visual;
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
