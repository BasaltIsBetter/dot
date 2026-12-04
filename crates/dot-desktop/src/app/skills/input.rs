use std::time::Instant;

use dot_transcript::to_f32;
use winit::keyboard::{Key, ModifiersState};

use crate::app::input::settings_pixels;
use crate::app::skills::facts_of;
use crate::app::{DesktopApp, Parts};
use crate::canvas::Layout;
use crate::event::{Keystroke, WindowAction};
use crate::skills::Outcome;
use crate::sound::Cue;

impl<P: Parts> DesktopApp<'_, P> {
    pub(in crate::app) fn skills_input(
        &mut self,
        action: &WindowAction,
        layout: &Layout,
        now: Instant,
    ) -> bool {
        if !self.skills_page.is_open() || self.fan.is_some() {
            return false;
        }
        match action {
            WindowAction::Commit(text) => {
                let typed = Keystroke {
                    key: Key::Character(text.as_str().into()),
                    text: Some(text.as_str().into()),
                    modifiers: ModifiersState::empty(),
                };
                self.skills_key(&typed, layout, now);
            }
            WindowAction::Compose(_) => {}
            WindowAction::Point(position) => {
                self.window.cursor = Some(*position);
                let at = [to_f32(position.x), to_f32(position.y)];
                let facts = facts_of(&self.sessions, &self.favorites, &self.settings);
                let board = self.skills_page.board(layout, &facts);
                let (dragging, hovered) =
                    (self.skills_page.is_dragging(), self.skills_page.hovered());
                let inside = board.holds_in_map(at);
                self.skills_page.move_to(at, &board);
                self.hear_the_skills((dragging, hovered, inside), at, now);
            }
            WindowAction::Release => {
                self.window.pressing = false;
                if self.skills_page.is_dragging() {
                    self.sounds.stop_bed();
                    self.cue(Cue::BoxDrop, now);
                }
                if let Some(at) = self.pointer() {
                    self.skills_release(at, layout, now);
                }
            }
            WindowAction::PressRight => self.close_skills(),
            WindowAction::Scroll(wheel) => {
                let facts = facts_of(&self.sessions, &self.favorites, &self.settings);
                let count = self.skills_page.board(layout, &facts).candidates.len();
                self.skills_page.wheel(settings_pixels(*wheel), count);
            }
            _ => return false,
        }
        true
    }

    pub(in crate::app) fn skills_key(
        &mut self,
        keystroke: &Keystroke,
        layout: &Layout,
        now: Instant,
    ) {
        if Self::toggles_skills(keystroke) {
            self.close_skills();
            return;
        }
        let facts = facts_of(&self.sessions, &self.favorites, &self.settings);
        let board = self.skills_page.board(layout, &facts);
        let outcome = self
            .skills_page
            .key(keystroke, (&board, facts.skills.loaded()));
        self.follow_skills(outcome, layout, now);
    }

    pub(in crate::app) fn skills_press(&mut self, at: [f32; 2], layout: &Layout, now: Instant) {
        let shift = self.window.modifiers.shift_key();
        let facts = facts_of(&self.sessions, &self.favorites, &self.settings);
        let board = self.skills_page.board(layout, &facts);
        let outcome = self
            .skills_page
            .press(at, shift, (&board, facts.skills.loaded()));
        self.follow_skills(outcome, layout, now);
    }

    fn skills_release(&mut self, at: [f32; 2], layout: &Layout, now: Instant) {
        let facts = facts_of(&self.sessions, &self.favorites, &self.settings);
        let board = self.skills_page.board(layout, &facts);
        let outcome = self.skills_page.release(at, (&board, facts.busy));
        self.follow_skills(outcome, layout, now);
    }

    fn follow_skills(&mut self, outcome: Outcome, layout: &Layout, now: Instant) {
        match outcome {
            Outcome::Nothing => {}
            Outcome::Close => self.close_skills(),
            Outcome::Load(name) => {
                let opened = self.sessions.active_mut();
                if let Some(change) = opened.skills.load(&name) {
                    opened.replies.load_skill(change);
                    self.skills_page.flash(&name, now);
                    self.cue(Cue::Spawn, now);
                }
            }
            Outcome::Unload(name) => {
                let opened = self.sessions.active_mut();
                if let Some(change) = opened.skills.unload(&name) {
                    opened.replies.load_skill(change);
                    self.cue(Cue::Remove, now);
                }
            }
            Outcome::Star(name) => self.star(&name, layout, now),
            Outcome::Forget => self.forget_the_conversation(now),
            Outcome::LastExchange => {
                self.close_skills();
                self.sessions.active_mut().conversation.come_back();
            }
        }
        let facts = facts_of(&self.sessions, &self.favorites, &self.settings);
        let board = self.skills_page.board(layout, &facts);
        self.skills_page.settle(&board);
    }

    fn hear_the_skills(
        &mut self,
        (dragged, hovered, inside): (bool, usize, bool),
        at: [f32; 2],
        now: Instant,
    ) {
        let width = to_f32(f64::from(self.window.size.width.max(1)));
        let position = f64::from((at[0] / width).clamp(0.0, 1.0));
        if !self.skills_page.is_dragging() {
            if self.skills_page.hovered() != hovered {
                self.cue_at(Cue::BoxHover, at[0], now);
            }
            return;
        }
        if !dragged {
            self.cue_at(Cue::BoxGrab, at[0], now);
            self.heeded.held_at = Some((at, now));
            self.start_bed(position, at[0]);
            return;
        }
        let facts = facts_of(&self.sessions, &self.favorites, &self.settings);
        let layout = self.layout(now);
        let now_inside = self.skills_page.board(&layout, &facts).holds_in_map(at);
        if now_inside != inside {
            self.cue_at(Cue::BoxHop, at[0], now);
        }
        self.move_bed(position, at, now);
    }

    fn star(&mut self, name: &str, layout: &Layout, now: Instant) {
        if let Some(at) = self.favorites.iter().position(|favorite| favorite == name) {
            self.favorites.remove(at);
            self.cue(Cue::Remove, now);
        } else {
            self.favorites.push(name.to_owned());
            self.cue(Cue::Pin, now);
        }
        self.skills_page.star(name, now);
        self.keeper.keep_favorites(self.favorites.clone());
        let facts = facts_of(&self.sessions, &self.favorites, &self.settings);
        let board = self.skills_page.board(layout, &facts);
        self.skills_page.follow(name, &board);
    }

    fn forget_the_conversation(&mut self, now: Instant) {
        let opened = self.sessions.active_mut();
        if opened.conversation.is_live() || !opened.conversation.has_exchanges() {
            return;
        }
        opened.conversation.clear(now);
        opened.replies.clear();
        self.cue(Cue::Remove, now);
        let opened = self.sessions.active_mut();
        for name in opened.skills.loaded().to_vec() {
            if let Some(change) = opened.skills.reload(&name) {
                opened.replies.load_skill(change);
            }
        }
    }
}
