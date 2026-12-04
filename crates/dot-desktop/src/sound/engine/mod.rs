mod bed;
mod limiter;
mod playing;
mod room;

use std::time::{Duration, Instant};

use dot_transcript::to_f32;

use crate::sound::voice::Voice;
use crate::sound::{Bed, Command};

use self::bed::Train;
use self::limiter::Limiter;
use self::playing::{CUT_SECONDS, Playing};
use self::room::Room;

pub(crate) const MAX_VOICES: usize = 48;
const BED_SOUND: u64 = 0;
const SCRAMBLE: u64 = 0x9E37_79B9_7F4A_7C15;
const MULTIPLIER: u64 = 0x2545_F491_4F6C_DD1D;
const HALF_RANGE: f64 = 2_147_483_648.0;
const STALE: Duration = Duration::from_millis(80);

#[derive(Debug)]
pub(crate) struct Engine {
    rate: f64,
    frame: u64,
    voices: Vec<Playing>,
    random: Random,
    gain: f64,
    target: f64,
    glide: f64,
    room: Room,
    limiter: Limiter,
    train: Option<Train>,
}

#[derive(Clone, Debug)]
pub(crate) struct Random(u64);

impl Engine {
    pub(crate) fn new(rate: f64, seed: u64) -> Self {
        let mut random = Random::new(seed);
        Self {
            rate,
            frame: 0,
            voices: Vec::with_capacity(MAX_VOICES),
            room: Room::new(rate, &mut random),
            random,
            gain: 0.0,
            target: 0.0,
            glide: (-1.0 / (CUT_SECONDS * rate)).exp(),
            limiter: Limiter::new(rate),
            train: None,
        }
    }

    pub(crate) fn command(&mut self, command: Command, now: Instant) {
        match command {
            Command::Play { voice, sound, at } => {
                if is_stale(at, voice.delay, now) {
                    return;
                }
                let delay = seconds_to_frames(voice.delay, self.rate);
                let start = self.frame_of(at, now) + delay;
                self.start(voice, sound, start);
            }
            Command::Cut(sound) => {
                let frame = self.frame;
                self.voices
                    .iter_mut()
                    .filter(|voice| voice.sound() == sound)
                    .for_each(|voice| voice.cut(frame));
            }
            Command::Gain(gain) => self.target = f64::from(gain),
            Command::Bed(Bed::Start {
                position,
                strength,
                pan,
            }) => self.train = Some(Train::start((position, strength), pan, self.frame)),
            Command::Bed(Bed::Move {
                position,
                strength,
                speed,
                pan,
                at,
            }) => {
                let frame = self.frame_of(at, now);
                if let Some(train) = self.train.as_mut() {
                    train.move_to((position, strength, speed), pan, frame);
                }
            }
            Command::Bed(Bed::Stop) => self.train = None,
        }
    }

    pub(crate) fn render(&mut self, out: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        let frames = u64::try_from(out.len() / channels).unwrap_or(0);
        let end = self.frame + frames;
        while let Some((voice, at)) = self
            .train
            .as_mut()
            .and_then(|train| train.click_before(end, self.rate))
        {
            self.start(voice, BED_SOUND, at);
        }
        for (frame, samples) in (self.frame..).zip(out.chunks_mut(channels)) {
            let [left, right] = self.mix(frame);
            match samples {
                [only] => *only = to_f32(f64::midpoint(left, right)),
                [first, second, rest @ ..] => {
                    *first = to_f32(left);
                    *second = to_f32(right);
                    rest.fill(0.0);
                }
                [] => {}
            }
        }
        self.frame = end;
        self.voices.retain(|voice| !voice.is_done(end));
    }

    pub(crate) fn is_idle(&self) -> bool {
        self.voices.is_empty() && self.train.is_none() && self.room.is_silent()
    }

    #[cfg(test)]
    pub(crate) fn voice_count(&self) -> usize {
        self.voices.len()
    }

    fn mix(&mut self, frame: u64) -> [f64; 2] {
        let mut dry = [0.0; 2];
        let mut wet = [0.0; 2];
        for voice in &mut self.voices {
            let sample = voice.sample(frame);
            for channel in 0..2 {
                let panned = sample * voice.gains[channel];
                dry[channel] += panned;
                wet[channel] += panned * voice.wet();
            }
        }
        let reverb = self.room.next(wet.map(to_f32));
        self.gain = self.target + (self.gain - self.target) * self.glide;
        let gain = self.gain;
        self.limiter
            .next([0, 1].map(|channel| (dry[channel] + f64::from(reverb[channel])) * gain))
    }

    fn start(&mut self, voice: Voice, sound: u64, start: u64) {
        if self.voices.len() >= MAX_VOICES {
            return;
        }
        let seed = self.random.next();
        self.voices
            .push(Playing::new(voice, (sound, start), self.rate, seed));
    }

    fn frame_of(&self, at: Instant, now: Instant) -> u64 {
        let ahead = at.saturating_duration_since(now).as_secs_f64();
        self.frame + seconds_to_frames(ahead, self.rate)
    }
}

impl Random {
    pub(crate) const fn new(seed: u64) -> Self {
        let scrambled = seed ^ SCRAMBLE;
        Self(if scrambled == 0 { SCRAMBLE } else { scrambled })
    }

    pub(crate) const fn next(&mut self) -> u64 {
        let mut state = self.0;
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        self.0 = state;
        state.wrapping_mul(MULTIPLIER)
    }

    pub(crate) fn sample(&mut self) -> f64 {
        let high = u32::try_from(self.next() >> 32).unwrap_or(0);
        f64::from(high) / HALF_RANGE - 1.0
    }
}

fn is_stale(at: Instant, delay: f64, now: Instant) -> bool {
    let due = at + Duration::try_from_secs_f64(delay).unwrap_or_default();
    now.saturating_duration_since(due) > STALE
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a positive, finite duration in frames, rounded; a float cast to u64 saturates"
)]
pub(crate) fn seconds_to_frames(seconds: f64, rate: f64) -> u64 {
    (seconds * rate).round().max(0.0) as u64
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sound/engine/mod.rs"]
mod tests;
