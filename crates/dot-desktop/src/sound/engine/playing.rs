use std::f64::consts::{FRAC_PI_2, TAU};

use crate::sound::engine::{Random, seconds_to_frames};
use crate::sound::voice::{Filter, Voice, Wave};

pub(crate) const SILENCE: f64 = 1e-4;
pub(crate) const CUT_SECONDS: f64 = 0.012;
const CUT_STOP_TIME_CONSTANTS: f64 = 6.0;
const SOURCE_TAIL_SECONDS: f64 = 0.02;
const FM_RATIO: f64 = 3.01;
const FM_DEVIATION_FLOOR: f64 = 0.1;
const PAN_WIDTH: f64 = 0.85;
const DECIBELS_TO_AMPLITUDE: f64 = 0.05;

#[derive(Debug)]
pub(crate) struct Playing {
    voice: Voice,
    sound: u64,
    start: u64,
    end: u64,
    rate: f64,
    phase: f64,
    modulator_phase: f64,
    noise: Random,
    filter: Biquad,
    cut: Option<(u64, f64)>,
    pub(crate) gains: [f64; 2],
}

#[derive(Debug, Default)]
struct Biquad {
    feed: [f64; 3],
    back: [f64; 2],
    state: [f64; 2],
}

impl Playing {
    pub(crate) fn new(voice: Voice, (sound, start): (u64, u64), rate: f64, seed: u64) -> Self {
        let tail = seconds_to_frames(voice.seconds() + SOURCE_TAIL_SECONDS, rate);
        Self {
            voice,
            sound,
            start,
            end: start + tail,
            rate,
            phase: 0.0,
            modulator_phase: 0.0,
            noise: Random::new(seed),
            filter: voice.filter.map_or_else(Biquad::default, |filter| {
                Biquad::of(filter, voice.frequency, voice.q, rate)
            }),
            cut: None,
            gains: pan_gains(voice.pan.unwrap_or(0.0)),
        }
    }

    pub(crate) const fn sound(&self) -> u64 {
        self.sound
    }

    pub(crate) const fn wet(&self) -> f64 {
        self.voice.wet
    }

    pub(crate) const fn is_done(&self, frame: u64) -> bool {
        frame >= self.end
    }

    pub(crate) fn cut(&mut self, frame: u64) {
        if self.cut.is_some() {
            return;
        }
        if frame <= self.start {
            self.end = frame;
            return;
        }
        let held = self.level(self.seconds_at(frame));
        self.cut = Some((frame, held));
        let stop = frame + seconds_to_frames(CUT_SECONDS * CUT_STOP_TIME_CONSTANTS, self.rate);
        self.end = self.end.min(stop);
    }

    pub(crate) fn sample(&mut self, frame: u64) -> f64 {
        if frame < self.start || frame >= self.end {
            return 0.0;
        }
        let seconds = self.seconds_at(frame);
        let level = match self.cut {
            Some((at, held)) => held * (-(self.seconds_between(at, frame)) / CUT_SECONDS).exp(),
            None => self.level(seconds),
        };
        let source = match self.voice.filter {
            Some(_) => self.filter.next(self.noise.sample()),
            None => self.oscillate(seconds),
        };
        source * level
    }

    pub(crate) fn level(&self, seconds: f64) -> f64 {
        let attack = self.voice.attack_seconds();
        let gain = self.voice.gain;
        if seconds < attack {
            return gain * seconds.max(0.0) / attack;
        }
        if gain <= 0.0 || self.voice.decay <= 0.0 {
            return SILENCE.min(gain);
        }
        let progress = ((seconds - attack) / self.voice.decay).min(1.0);
        gain * (SILENCE / gain).powf(progress)
    }

    fn oscillate(&mut self, seconds: f64) -> f64 {
        let frequency = self.frequency_at(seconds);
        let mut instant = frequency;
        if let Some(index) = self.voice.index.filter(|index| *index != 0.0) {
            let deviation = index * self.voice.frequency * FM_RATIO;
            let floor = deviation.mul_add(FM_DEVIATION_FLOOR, 1.0);
            let progress = (seconds / self.voice.seconds()).clamp(0.0, 1.0);
            let depth = deviation * (floor / deviation).powf(progress);
            instant = depth.mul_add(self.modulator_phase.sin(), frequency);
            self.modulator_phase = advance(self.modulator_phase, frequency * FM_RATIO, self.rate);
        }
        let step = instant / self.rate;
        let value = match self.voice.wave {
            Wave::Sine => self.phase.sin(),
            Wave::Square => square(self.phase / TAU, step.abs()),
        };
        self.phase = advance(self.phase, instant, self.rate);
        value
    }

    fn frequency_at(&self, seconds: f64) -> f64 {
        let from = self.voice.frequency;
        let Some(to) = self.voice.glide_to.filter(|to| *to != 0.0 && from != 0.0) else {
            return from;
        };
        let glide = self.voice.glide.unwrap_or_else(|| self.voice.seconds());
        if glide <= 0.0 || seconds >= glide {
            return to;
        }
        from * (to / from).powf(seconds.max(0.0) / glide)
    }

    fn seconds_at(&self, frame: u64) -> f64 {
        self.seconds_between(self.start, frame)
    }

    fn seconds_between(&self, from: u64, to: u64) -> f64 {
        let frames = to.saturating_sub(from);
        f64::from(u32::try_from(frames).unwrap_or(u32::MAX)) / self.rate
    }
}

impl Biquad {
    fn of(filter: Filter, frequency: f64, q: f64, rate: f64) -> Self {
        let nyquist = rate / 2.0;
        let angle = TAU * frequency.clamp(1.0, nyquist * 0.999) / rate;
        let (sine, cosine) = angle.sin_cos();
        let (feed, alpha) = match filter {
            Filter::Bandpass => {
                let alpha = sine / (2.0 * q.max(f64::EPSILON));
                ([alpha, 0.0, -alpha], alpha)
            }
            Filter::Highpass => {
                let alpha = sine / (2.0 * 10f64.powf(q * DECIBELS_TO_AMPLITUDE));
                let edge = f64::midpoint(1.0, cosine);
                ([edge, -(1.0 + cosine), edge], alpha)
            }
        };
        let norm = 1.0 + alpha;
        Self {
            feed: feed.map(|coefficient| coefficient / norm),
            back: [-2.0 * cosine / norm, (1.0 - alpha) / norm],
            state: [0.0; 2],
        }
    }

    fn next(&mut self, input: f64) -> f64 {
        let output = self.feed[0].mul_add(input, self.state[0]);
        self.state[0] = self.feed[1].mul_add(input, self.state[1]) - self.back[0] * output;
        self.state[1] = self.feed[2].mul_add(input, -self.back[1] * output);
        output
    }
}

pub(crate) fn pan_gains(pan: f64) -> [f64; 2] {
    let position = f64::midpoint(pan.clamp(-1.0, 1.0) * PAN_WIDTH, 1.0);
    let (right, left) = (position * FRAC_PI_2).sin_cos();
    [left, right]
}

fn advance(phase: f64, frequency: f64, rate: f64) -> f64 {
    (phase + TAU * frequency / rate).rem_euclid(TAU)
}

fn square(position: f64, step: f64) -> f64 {
    let naive = if position < 0.5 { 1.0 } else { -1.0 };
    naive + blep(position, step) - blep((position + 0.5).fract(), step)
}

fn blep(position: f64, step: f64) -> f64 {
    if step <= 0.0 {
        return 0.0;
    }
    if position < step {
        let ratio = position / step;
        return ratio + ratio - ratio * ratio - 1.0;
    }
    if position > 1.0 - step {
        let ratio = (position - 1.0) / step;
        return ratio * ratio + ratio + ratio + 1.0;
    }
    0.0
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sound/engine/playing.rs"]
mod tests;
