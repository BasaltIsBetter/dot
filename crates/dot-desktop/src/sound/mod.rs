mod cue;
#[cfg_attr(
    all(not(target_os = "macos"), not(test)),
    expect(
        dead_code,
        reason = "only the macOS speaker plays the engine; Linux is silent"
    )
)]
mod engine;
mod speaker;
mod ticks;
mod voice;

use std::time::{Duration, Instant};

use dot_api::{Toggle, Volume};

pub(crate) use self::cue::Cue;
#[cfg(target_os = "macos")]
pub(crate) use self::engine::Engine;
pub(crate) use self::speaker::Speaker;
pub(crate) use self::voice::Voice;

use self::cue::word_tick;
use self::ticks::{Cascade, MAX_ROW_LAG, MAX_WORD_LAG, WordTicks};

const WRITING_SPEED: f64 = 0.5;
const PERCENT: f32 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Play {
        voice: Voice,
        sound: u64,
        at: Instant,
    },
    Cut(u64),
    Gain(f32),
    Bed(Bed),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Bed {
    Start {
        position: f64,
        strength: f64,
        pan: f64,
    },
    Move {
        position: f64,
        strength: f64,
        speed: f64,
        pan: f64,
        at: Instant,
    },
    Stop,
}

pub(crate) trait Output {
    fn send(&mut self, command: Command);
}

impl Output for Vec<Command> {
    fn send(&mut self, command: Command) {
        self.push(command);
    }
}

#[derive(Debug)]
pub(crate) struct Sounds<O> {
    output: O,
    on: bool,
    next_sound: u64,
    words: WordTicks,
    cascade: Cascade,
    bed: bool,
}

impl<O: Output> Sounds<O> {
    pub(crate) fn new(mut output: O, (sound, volume): (Toggle, Volume)) -> Self {
        let gain = gain(sound, volume);
        output.send(Command::Gain(gain));
        Self {
            output,
            on: is_heard(gain),
            next_sound: 0,
            words: WordTicks::default(),
            cascade: Cascade::default(),
            bed: false,
        }
    }

    pub(crate) fn tune(&mut self, sound: Toggle, volume: Volume) {
        let gain = gain(sound, volume);
        self.on = is_heard(gain);
        self.output.send(Command::Gain(gain));
        if !self.on {
            self.stop_bed();
        }
    }

    pub(crate) fn play(&mut self, cue: Cue, pan: f64, now: Instant) -> Option<u64> {
        self.voices(cue.voices().into_iter(), pan, now)
    }

    pub(crate) fn reveal(&mut self, index: usize, pan: f64, now: Instant) {
        let delay = self.cascade.next(now).as_secs_f64();
        let voices = Cue::BoxRevealed { index }.voices().into_iter();
        self.voices(voices.map(|voice| voice.delayed(delay)), pan, now);
    }

    pub(crate) fn write(&mut self, words: u32, pan: f64, now: Instant) {
        self.ticks(1.0, (words, MAX_WORD_LAG), (WRITING_SPEED, pan), now);
    }

    pub(crate) fn tick(
        &mut self,
        direction: f64,
        count: u32,
        (speed, pan): (f64, f64),
        now: Instant,
    ) {
        self.ticks(direction, (count, MAX_ROW_LAG), (speed, pan), now);
    }

    fn ticks(
        &mut self,
        direction: f64,
        (count, lag): (u32, Duration),
        (speed, pan): (f64, f64),
        now: Instant,
    ) {
        if !self.on || count == 0 {
            return;
        }
        let sound = self.fresh_sound();
        let planned = self.words.plan(count, (sound, lag), now);
        for abandoned in planned.abandoned {
            self.output.send(Command::Cut(abandoned));
        }
        let tick = word_tick(direction, speed).panned(pan);
        for delay in planned.delays {
            let voice = tick.delayed(delay.as_secs_f64());
            self.output.send(Command::Play {
                voice,
                sound,
                at: now,
            });
        }
    }

    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "only a held gesture cuts a whole sound, and Dot has none yet"
        )
    )]
    pub(crate) fn cut(&mut self, sound: u64) {
        self.output.send(Command::Cut(sound));
    }

    pub(crate) fn start_bed(&mut self, (position, strength): (f64, f64), pan: f64) {
        if !self.on {
            return;
        }
        self.bed = true;
        self.output.send(Command::Bed(Bed::Start {
            position,
            strength,
            pan,
        }));
    }

    pub(crate) fn move_bed(
        &mut self,
        (position, strength, speed): (f64, f64, f64),
        pan: f64,
        now: Instant,
    ) {
        if !self.bed {
            return;
        }
        self.output.send(Command::Bed(Bed::Move {
            position,
            strength,
            speed,
            pan,
            at: now,
        }));
    }

    pub(crate) fn stop_bed(&mut self) {
        if std::mem::take(&mut self.bed) {
            self.output.send(Command::Bed(Bed::Stop));
        }
    }

    #[cfg(test)]
    pub(crate) const fn output(&self) -> &O {
        &self.output
    }

    #[cfg(test)]
    pub(crate) fn output_mut(&mut self) -> &mut O {
        &mut self.output
    }

    fn voices(
        &mut self,
        voices: impl Iterator<Item = Voice>,
        pan: f64,
        now: Instant,
    ) -> Option<u64> {
        if !self.on {
            return None;
        }
        let sound = self.fresh_sound();
        for voice in voices {
            let voice = voice.panned(pan);
            self.output.send(Command::Play {
                voice,
                sound,
                at: now,
            });
        }
        Some(sound)
    }

    fn fresh_sound(&mut self) -> u64 {
        self.next_sound = self.next_sound.wrapping_add(1);
        self.next_sound
    }
}

pub(crate) fn gain(sound: Toggle, volume: Volume) -> f32 {
    if !sound.is_on() {
        return 0.0;
    }
    f32::from(volume.percent()) / PERCENT
}

fn is_heard(gain: f32) -> bool {
    gain > 0.0
}

pub(crate) fn pan_at(x: f32, width: f32) -> f64 {
    if width <= 0.0 {
        return 0.0;
    }
    f64::from((x / width).clamp(0.0, 1.0)).mul_add(2.0, -1.0)
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/sound/mod.rs"]
pub(crate) mod tests;
