use crate::sound::cue::{bed_click, bed_rate};
use crate::sound::engine::seconds_to_frames;
use crate::sound::voice::Voice;

const SPEED_HOLD_SECONDS: f64 = 0.09;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Train {
    position: f64,
    strength: f64,
    speed: f64,
    pan: f64,
    moved_at: u64,
    next_at: u64,
}

impl Train {
    pub(crate) const fn start((position, strength): (f64, f64), pan: f64, frame: u64) -> Self {
        Self {
            position,
            strength,
            speed: 0.0,
            pan,
            moved_at: frame,
            next_at: frame,
        }
    }

    pub(crate) const fn move_to(
        &mut self,
        (position, strength, speed): (f64, f64, f64),
        pan: f64,
        frame: u64,
    ) {
        self.position = position;
        self.strength = strength;
        self.speed = speed;
        self.pan = pan;
        self.moved_at = frame;
    }

    pub(crate) fn click_before(&mut self, end: u64, rate: f64) -> Option<(Voice, u64)> {
        if self.next_at >= end {
            return None;
        }
        let at = self.next_at;
        let resting =
            at.saturating_sub(self.moved_at) > seconds_to_frames(SPEED_HOLD_SECONDS, rate);
        let speed = if resting { 0.0 } else { self.speed };
        let period = seconds_to_frames(bed_rate(self.strength).recip(), rate).max(1);
        self.next_at = at + period;
        Some((bed_click(self.position, speed).panned(self.pan), at))
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sound/engine/bed.rs"]
mod tests;
