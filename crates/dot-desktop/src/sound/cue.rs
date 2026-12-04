use crate::sound::voice::{Filter, Voice};

const PENTATONIC: [f64; 5] = [1.0, 9.0 / 8.0, 5.0 / 4.0, 3.0 / 2.0, 5.0 / 3.0];
const E4_HZ: f64 = 329.63;
const DEGREES_PER_OCTAVE: i32 = 5;
const HOLD_PIP_DEGREES: [i32; 5] = [5, 7, 8, 9, 10];
const COLLAPSE_DEGREES: [i32; 3] = [12, 9, 5];
const COLLAPSE_GAP_SECONDS: f64 = 0.035;
const HIGHEST_REVEALED: usize = 5;
const PIN_SECOND_NOTE_SECONDS: f64 = 0.07;
const LARGEST_INDEX: u8 = 32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Cue {
    KnobHover,
    KnobGrab,
    KnobRelease,
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "Dot has no held gesture yet; the sweep waits for one"
        )
    )]
    HoldSweep {
        seconds: f64,
    },
    Spawn,
    Remove,
    BoxRevealed {
        index: usize,
    },
    Collapse,
    MenuReady,
    MenuFailed,
    Candidate {
        index: usize,
    },
    Take,
    Graduation {
        fraction: f64,
        is_major: bool,
    },
    Sector {
        index: usize,
    },
    Ruler {
        step: u32,
        steps: u32,
    },
    HandOff,
    Realized {
        confidence: f64,
    },
    Pin,
    BoxHover,
    BoxGrab,
    BoxHop,
    BoxDrop,
    BoxCreate,
}

impl Cue {
    pub(crate) fn voices(self) -> Vec<Voice> {
        match self {
            Self::KnobHover => vec![Voice::noise(Filter::Highpass, 6500.0, 0.008, 0.1).q(0.7)],
            Self::KnobGrab => latch(2200.0, 3200.0, [0.35, 0.25]),
            Self::KnobRelease => latch(3200.0, 2200.0, [0.25, 0.3]),
            Self::HoldSweep { seconds } => hold_sweep(seconds),
            Self::Spawn => vec![
                Voice::noise(Filter::Highpass, 5000.0, 0.006, 0.18),
                Voice::noise(Filter::Highpass, 5000.0, 0.006, 0.18).delayed(0.045),
                Voice::tone(note(12), 0.03, 0.05).delayed(0.045),
            ],
            Self::Remove => vec![
                Voice::noise(Filter::Highpass, 5000.0, 0.006, 0.18),
                Voice::noise(Filter::Highpass, 3500.0, 0.006, 0.12).delayed(0.04),
            ],
            Self::BoxRevealed { index } => {
                let degree = 8 + degree_of(index.min(HIGHEST_REVEALED)) * 2;
                vec![Voice::tone(note(degree), 0.03, 0.07)]
            }
            Self::Collapse => collapse(),
            Self::MenuReady => vec![Voice::tone(note(15), 0.06, 0.07).fm(2.0)],
            Self::MenuFailed => vec![
                Voice::tone(196.0, 0.05, 0.025).square(),
                Voice::tone(196.0, 0.05, 0.025).square().delayed(0.08),
            ],
            Self::Candidate { index } => vec![
                click(2400.0, 0.12).decay(0.003),
                Voice::tone(note(5 + degree_of(index) * 2), 0.02, 0.06),
            ],
            Self::Take => vec![
                click(1800.0, 0.3),
                click(3000.0, 0.2).delayed(0.01),
                Voice::tone(note(10), 0.04, 0.08).delayed(0.015),
                Voice::tone(note(14), 0.08, 0.07).delayed(0.05),
            ],
            Self::Graduation { fraction, is_major } => graduation(fraction, is_major),
            Self::Sector { index } => vec![
                click(1800.0, 0.3),
                Voice::tone(note(5 + degree_of(index) * 3), 0.04, 0.07),
            ],
            Self::Ruler { step, steps } => ruler(step, steps),
            Self::HandOff => vec![
                click(3000.0, 0.2),
                click(2000.0, 0.25).delayed(0.012),
                Voice::tone(note(10), 0.04, 0.06).fm(1.2).delayed(0.04),
            ],
            Self::Realized { confidence } => {
                let degree = 5 + rounded(confidence.clamp(0.0, 1.0) * 10.0);
                vec![Voice::tone(note(degree), 0.04, 0.06).fm(1.2)]
            }
            Self::Pin => vec![
                Voice::tone(note(13), 0.1, 0.06).attack(0.003),
                Voice::tone(note(15), 0.3, 0.07)
                    .attack(0.003)
                    .delayed(PIN_SECOND_NOTE_SECONDS),
            ],
            Self::BoxHover => vec![Voice::noise(Filter::Highpass, 7000.0, 0.006, 0.08).q(0.7)],
            Self::BoxGrab => latch(2000.0, 2800.0, [0.3, 0.2]),
            Self::BoxHop => vec![click(2800.0, 0.25).decay(0.004)],
            Self::BoxDrop => latch(2800.0, 2000.0, [0.2, 0.25]),
            Self::BoxCreate => vec![
                click(2400.0, 0.2),
                Voice::tone(note(10), 0.03, 0.07).delayed(0.01),
                Voice::tone(note(14), 0.04, 0.06).delayed(0.05),
            ],
        }
    }
}

pub(crate) fn note(degree: i32) -> f64 {
    let octave = degree.div_euclid(DEGREES_PER_OCTAVE);
    let step = degree.rem_euclid(DEGREES_PER_OCTAVE);
    let ratio = usize::try_from(step).map_or(1.0, |step| PENTATONIC[step]);
    E4_HZ * 2f64.powi(octave) * ratio
}

pub(crate) fn word_tick(direction: f64, speed: f64) -> Voice {
    let frequency = if direction > 0.0 { 2400.0 } else { 1800.0 };
    let gain = 0.1 * 0.3f64.mul_add(-speed.clamp(0.0, 1.0), 1.0);
    Voice::noise(Filter::Bandpass, frequency, 0.003, gain).q(2.0)
}

pub(crate) fn bed_click(position: f64, speed: f64) -> Voice {
    Voice::noise(
        Filter::Bandpass,
        2400.0f64.mul_add(position, 1200.0),
        0.003,
        0.25f64.mul_add(speed, 0.05),
    )
    .q(3.0)
}

pub(crate) fn bed_rate(strength: f64) -> f64 {
    25.0f64.mul_add(strength, 5.0)
}

fn hold_sweep(seconds: f64) -> Vec<Voice> {
    let pip_count = f64::from(u8::try_from(HOLD_PIP_DEGREES.len()).unwrap_or(u8::MAX));
    let pips = (0u8..).zip(HOLD_PIP_DEGREES).map(|(step, degree)| {
        let step = f64::from(step);
        Voice::tone(note(degree), 0.02, step.mul_add(0.008, 0.015))
            .attack(0.003)
            .wet(0.15)
            .delayed(seconds * 0.88 * (step / pip_count).sqrt())
    });
    let thump = Voice::tone(110.0, 0.06, 0.2)
        .glide_to(60.0, 0.05)
        .attack(0.003)
        .wet(0.2)
        .delayed(seconds);
    let snap = click(1800.0, 0.08).decay(0.004).wet(0.2).delayed(seconds);
    pips.chain([thump, snap]).collect()
}

fn collapse() -> Vec<Voice> {
    (0u8..)
        .zip(COLLAPSE_DEGREES)
        .map(|(step, degree)| {
            Voice::tone(note(degree), 0.03, 0.07).delayed(f64::from(step) * COLLAPSE_GAP_SECONDS)
        })
        .collect()
}

fn graduation(fraction: f64, is_major: bool) -> Vec<Voice> {
    let gain = if is_major { 0.07 } else { 0.03 };
    let mut voices = vec![Voice::tone(330.0 * 2f64.powf(fraction * 2.0), 0.012, gain)];
    if is_major {
        voices.push(click(2400.0, 0.2));
    }
    voices
}

fn ruler(step: u32, steps: u32) -> Vec<Voice> {
    let share = f64::from(step) / f64::from(steps.max(1));
    let mut voices = vec![click(2000.0, share.mul_add(0.3, 0.06)).decay(0.004)];
    if step == steps {
        voices.push(Voice::tone(110.0, 0.04, 0.25));
    }
    voices
}

fn click(frequency: f64, gain: f64) -> Voice {
    Voice::noise(Filter::Bandpass, frequency, 0.005, gain).q(3.0)
}

fn latch(first: f64, second: f64, gains: [f64; 2]) -> Vec<Voice> {
    vec![
        click(first, gains[0]),
        click(second, gains[1]).delayed(0.012),
    ]
}

fn degree_of(index: usize) -> i32 {
    i32::from(u8::try_from(index).map_or(LARGEST_INDEX, |index| index.min(LARGEST_INDEX)))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the value is rounded and within 0 to 10 first"
)]
fn rounded(value: f64) -> i32 {
    value.round() as i32
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/sound/cue.rs"]
mod tests;
