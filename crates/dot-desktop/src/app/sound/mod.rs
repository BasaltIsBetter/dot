use std::time::Instant;

use dot_api::Settings;
use dot_transcript::to_f32;

use crate::app::{DesktopApp, Parts, Screen};
use crate::canvas::Layout;
use crate::conversation::{Heard, Stage};
use crate::sessions::Hit;
use crate::settings::Setting;
use crate::sound::{Cue, pan_at};

const PENTATONIC_STEPS: usize = 5;
const BESIDE_THE_RAIL: f32 = 120.0;
const BED_STRENGTH_TOKENS: f64 = 20_000.0;
const BED_SPEED_POINTS: f32 = 40.0;
const ROWS_FOR_FULL_SPEED: f64 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Sounding {
    Cue(Cue),
    Write(u32),
    Reveal(usize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Heeded {
    pub(crate) sector: Option<usize>,
    pub(crate) dial: Option<usize>,
    pub(crate) card: Option<usize>,
    pub(crate) over_file: bool,
    pub(crate) held_at: Option<([f32; 2], Instant)>,
    pub(crate) scrolled: f64,
    pub(crate) clearing: bool,
}

impl<P: Parts> DesktopApp<'_, P> {
    pub(super) fn cue(&mut self, cue: Cue, now: Instant) -> Option<u64> {
        self.sounds.play(cue, 0.0, now)
    }

    pub(super) fn cue_at(&mut self, cue: Cue, x: f32, now: Instant) -> Option<u64> {
        let pan = self.pan(x);
        self.sounds.play(cue, pan, now)
    }

    pub(super) fn listen(&mut self, now: Instant) {
        let hidden = self.window.hidden;
        let heard: Vec<(bool, Vec<Heard>)> = self
            .sessions
            .each_mut()
            .map(|(shown, opened)| (shown && !hidden, opened.conversation.take_heard()))
            .filter(|(_, heard)| !heard.is_empty())
            .collect();
        if heard.is_empty() {
            return;
        }
        let stage = Stage::of(&self.layout(now));
        let [left, right] = stage.column;
        let aside = stage
            .rail
            .map_or(stage.width - BESIDE_THE_RAIL, |[from, to]| {
                f32::midpoint(from, to)
            });
        for (shown, heard) in heard {
            for each in heard {
                let x = match each {
                    Heard::Words { share, .. } if shown => left + (right - left) * to_f32(share),
                    _ if shown => right,
                    _ => aside,
                };
                for sounding in soundings(each, shown) {
                    self.sound(sounding, x, now);
                }
            }
        }
    }

    pub(super) fn tune_sounds(&mut self, before: &Settings) {
        let settings = self.settings;
        if (settings.sound, settings.volume) != (before.sound, before.volume) {
            self.sounds.tune(settings.sound, settings.volume);
        }
    }

    pub(super) fn sound_setting(&mut self, setting: Setting, now: Instant) {
        let cue = match setting {
            Setting::Sound if self.settings.sound.is_on() => Cue::MenuReady,
            Setting::Sound => return,
            Setting::Volume => {
                let options = setting.options();
                let chosen = setting.chosen(&self.settings);
                let default = setting.chosen(self.keeper.defaults());
                Cue::Graduation {
                    fraction: share(chosen, options),
                    is_major: chosen == 0 || chosen + 1 == options || chosen == default,
                }
            }
            other => Cue::Sector {
                index: other.chosen(&self.settings) % PENTATONIC_STEPS,
            },
        };
        self.cue(cue, now);
    }

    pub(super) fn hover_sound(&mut self, at: [f32; 2], layout: &Layout, now: Instant) {
        let browsing = self.screen == Screen::Chat
            && !self.settings_screen.is_open()
            && !self.skills_page.is_open()
            && !self.editing.is_open()
            && self.fan.is_none();
        let card = if browsing {
            self.rail(layout, now)
                .and_then(|rail| rail.hit(at))
                .and_then(|hit| match hit {
                    Hit::Switch(index) | Hit::Name(index) => Some(index),
                    Hit::Open => Some(usize::MAX),
                    Hit::Close(_) => None,
                })
        } else {
            None
        };
        if card.is_some() && card != self.heeded.card {
            self.cue_at(Cue::KnobHover, at[0], now);
        }
        self.heeded.card = card;

        let cursor = winit::dpi::PhysicalPosition::new(f64::from(at[0]), f64::from(at[1]));
        let over_file = browsing
            && card.is_none()
            && self
                .sessions
                .active()
                .conversation
                .file_under(cursor, layout, now)
                .is_some();
        if over_file && !self.heeded.over_file {
            self.cue_at(Cue::BoxHover, at[0], now);
        }
        self.heeded.over_file = over_file;
    }

    pub(super) fn start_bed(&mut self, position: f64, x: f32) {
        let strength = self.held_strength();
        let pan = self.pan(x);
        self.sounds.start_bed((position, strength), pan);
    }

    pub(super) fn move_bed(&mut self, position: f64, at: [f32; 2], now: Instant) {
        let strength = self.held_strength();
        let reach = BED_SPEED_POINTS * to_f32(self.window.scale_factor.max(1.0));
        let speed = self.heeded.held_at.map_or(0.0, |(from, _)| {
            let moved = (at[0] - from[0]).hypot(at[1] - from[1]);
            f64::from((moved / reach).clamp(0.0, 1.0))
        });
        self.heeded.held_at = Some((at, now));
        let pan = self.pan(at[0]);
        self.sounds.move_bed((position, strength, speed), pan, now);
    }

    fn held_strength(&self) -> f64 {
        let tokens = self.skills_page.held().and_then(|name| {
            self.sessions
                .active()
                .skills
                .catalog()?
                .entry(name)
                .map(|entry| entry.tokens)
        });
        let tokens = tokens.map_or(BED_STRENGTH_TOKENS / 2.0, |tokens| {
            f64::from(u32::try_from(tokens).unwrap_or(u32::MAX))
        });
        (tokens / BED_STRENGTH_TOKENS).clamp(0.0, 1.0)
    }

    pub(super) fn tick_scrolled(&mut self, rows_up: f64, now: Instant) {
        let before = self.heeded.scrolled;
        self.heeded.scrolled += rows_up;
        let crossed = self.heeded.scrolled.trunc() - before.trunc();
        self.heeded.scrolled = self.heeded.scrolled.fract();
        if crossed == 0.0 {
            return;
        }
        let count = u32::try_from(dot_transcript::index(crossed.abs())).unwrap_or(u32::MAX);
        let speed = (crossed.abs() / ROWS_FOR_FULL_SPEED).clamp(0.0, 1.0);
        let pan = self.pointer_pan();
        self.sounds
            .tick(-crossed.signum(), count, (speed, pan), now);
    }

    pub(super) fn tick_rows(&mut self, direction: f64, count: u32, now: Instant) {
        let pan = self.pointer_pan();
        self.sounds.tick(direction, count, (0.0, pan), now);
    }

    fn sound(&mut self, sounding: Sounding, x: f32, now: Instant) {
        let pan = self.pan(x);
        match sounding {
            Sounding::Cue(cue) => {
                self.sounds.play(cue, pan, now);
            }
            Sounding::Write(words) => self.sounds.write(words, pan, now),
            Sounding::Reveal(index) => self.sounds.reveal(index, pan, now),
        }
    }

    fn pointer_pan(&self) -> f64 {
        self.pointer().map_or(0.0, |[x, _]| self.pan(x))
    }

    fn pan(&self, x: f32) -> f64 {
        let width = f32::from(u16::try_from(self.window.size.width).unwrap_or(u16::MAX));
        pan_at(x, width)
    }
}

pub(crate) fn soundings(heard: Heard, shown: bool) -> Vec<Sounding> {
    match heard {
        Heard::Settled => vec![Sounding::Cue(Cue::Pin)],
        Heard::Asked => vec![Sounding::Cue(Cue::MenuReady)],
        _ if !shown => Vec::new(),
        Heard::Words { count, .. } => vec![Sounding::Write(count)],
        Heard::ToolStarted { index, agent } => {
            let mut soundings = vec![Sounding::Reveal(index)];
            if agent {
                soundings.push(Sounding::Cue(Cue::Spawn));
            }
            soundings
        }
        Heard::ToolEnded { failed: true, .. } => vec![Sounding::Cue(Cue::MenuFailed)],
        Heard::ToolEnded { progress, .. } => vec![Sounding::Cue(Cue::Realized {
            confidence: progress,
        })],
    }
}

fn share(chosen: usize, options: usize) -> f64 {
    dot_transcript::rows(chosen) / dot_transcript::rows(options.saturating_sub(1).max(1))
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/app/sound.rs"]
mod tests;
