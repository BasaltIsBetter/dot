use std::time::{Duration, Instant};

use super::*;
use crate::sound::Cue;

const RATE: f64 = 48_000.0;
const BLOCK: usize = 512;

fn engine(gain: f32) -> (Engine, Instant) {
    let now = Instant::now();
    let mut engine = Engine::new(RATE, 3);
    engine.command(Command::Gain(gain), now);
    (engine, now)
}

fn render(engine: &mut Engine, blocks: usize) -> Vec<f32> {
    let mut all = Vec::new();
    for _ in 0..blocks {
        let mut out = vec![0.0; BLOCK * 2];
        engine.render(&mut out, 2);
        all.extend(out);
    }
    all
}

fn peak(samples: &[f32]) -> f32 {
    samples
        .iter()
        .fold(0.0, |peak, sample| peak.max(sample.abs()))
}

fn play(engine: &mut Engine, cue: Cue, now: Instant) {
    for voice in cue.voices() {
        engine.command(
            Command::Play {
                voice,
                sound: 9,
                at: now,
            },
            now,
        );
    }
}

#[test]
fn a_cue_sounds_then_the_engine_falls_idle() {
    let (mut engine, now) = engine(0.7);
    assert!(engine.is_idle());
    play(&mut engine, Cue::MenuReady, now);
    assert!(!engine.is_idle());
    let samples = render(&mut engine, 10);
    assert!(peak(&samples) > 0.01);
    assert!(
        samples
            .iter()
            .all(|sample| sample.is_finite() && sample.abs() <= 1.0)
    );
    assert!(engine.is_idle());
}

#[test]
fn no_more_than_forty_eight_voices_sound_at_once() {
    let (mut engine, now) = engine(0.7);
    for _ in 0..30 {
        play(&mut engine, Cue::Spawn, now);
    }
    assert_eq!(engine.voice_count(), MAX_VOICES);
}

#[test]
fn a_gain_of_zero_is_silence() {
    let (mut engine, now) = engine(0.0);
    play(&mut engine, Cue::Take, now);
    assert!(peak(&render(&mut engine, 10)) < 1e-6);
}

#[test]
fn the_volume_scales_the_sound() {
    let (mut loud, now) = engine(1.0);
    let (mut soft, _) = engine(0.25);
    play(&mut loud, Cue::Pin, now);
    play(&mut soft, Cue::Pin, now);
    let (loud, soft) = (peak(&render(&mut loud, 20)), peak(&render(&mut soft, 20)));
    assert!(
        soft < loud * 0.5 && soft > loud * 0.1,
        "{soft} against {loud}"
    );
}

#[test]
fn a_delayed_voice_waits_for_its_time() {
    let (mut engine, now) = engine(0.7);
    let voice = Cue::BoxHop.voices()[0].delayed(0.05);
    engine.command(
        Command::Play {
            voice,
            sound: 1,
            at: now,
        },
        now,
    );
    let samples = render(&mut engine, 8);
    let before = usize::try_from(seconds_to_frames(0.049, RATE)).unwrap() * 2;
    assert!(peak(&samples[..before]) < 1e-6);
    assert!(peak(&samples[before..]) > 1e-3);
}

#[test]
fn a_sound_asked_for_later_starts_later() {
    let (mut engine, now) = engine(0.7);
    let voice = Cue::BoxHop.voices()[0];
    let at = now + Duration::from_millis(20);
    engine.command(
        Command::Play {
            voice,
            sound: 1,
            at,
        },
        now,
    );
    let samples = render(&mut engine, 3);
    let before = usize::try_from(seconds_to_frames(0.019, RATE)).unwrap() * 2;
    assert!(peak(&samples[..before]) < 1e-6);
}

#[test]
fn a_cut_sound_is_gone_within_a_hundred_milliseconds() {
    let (mut engine, now) = engine(0.7);
    let voice = crate::sound::Voice::tone(440.0, 5.0, 0.3);
    engine.command(
        Command::Play {
            voice,
            sound: 4,
            at: now,
        },
        now,
    );
    render(&mut engine, 2);
    engine.command(Command::Cut(4), now);
    render(&mut engine, 10);
    assert_eq!(engine.voice_count(), 0);
}

#[test]
fn only_the_named_sound_is_cut() {
    let (mut engine, now) = engine(0.7);
    let voice = crate::sound::Voice::tone(440.0, 5.0, 0.3);
    engine.command(
        Command::Play {
            voice,
            sound: 4,
            at: now,
        },
        now,
    );
    engine.command(
        Command::Play {
            voice,
            sound: 5,
            at: now,
        },
        now,
    );
    engine.command(Command::Cut(4), now);
    render(&mut engine, 10);
    assert_eq!(engine.voice_count(), 1);
}

#[test]
fn the_hold_sweep_rings_in_the_room() {
    let (mut engine, now) = engine(0.7);
    play(&mut engine, Cue::HoldSweep { seconds: 0.0 }, now);
    let samples = render(&mut engine, 40);
    let late = 20 * BLOCK * 2;
    assert!(peak(&samples[late..]) > 1e-5, "no tail in the room");
}

#[test]
fn the_bed_clicks_until_it_stops() {
    let (mut engine, now) = engine(0.7);
    engine.command(
        Command::Bed(Bed::Start {
            position: 0.5,
            strength: 1.0,
            pan: 0.0,
        }),
        now,
    );
    assert!(peak(&render(&mut engine, 20)) > 1e-3);
    assert!(!engine.is_idle());
    engine.command(Command::Bed(Bed::Stop), now);
    render(&mut engine, 200);
    assert!(engine.is_idle());
}

#[test]
fn a_mono_output_gets_both_sides_mixed() {
    let (mut engine, now) = engine(0.7);
    play(&mut engine, Cue::MenuReady, now);
    let mut out = vec![0.0; BLOCK];
    engine.render(&mut out, 1);
    assert!(peak(&out) > 1e-3);
}

#[test]
fn extra_channels_stay_silent() {
    let (mut engine, now) = engine(0.7);
    play(&mut engine, Cue::MenuReady, now);
    let mut out = vec![0.0; BLOCK * 4];
    engine.render(&mut out, 4);
    assert!(
        out.chunks(4)
            .all(|frame| frame[2] == 0.0 && frame[3] == 0.0)
    );
}

#[test]
fn the_random_samples_stay_between_minus_one_and_one() {
    let mut random = Random::new(0);
    let samples: Vec<f64> = (0..10_000).map(|_| random.sample()).collect();
    assert!(samples.iter().all(|sample| (-1.0..1.0).contains(sample)));
    let mean = samples.iter().sum::<f64>() / 10_000.0;
    assert!(mean.abs() < 0.05);
}

#[test]
fn a_sound_too_late_to_play_on_time_is_skipped() {
    let (mut engine, now) = engine(0.7);
    let voice = Cue::BoxHop.voices()[0];
    let asked = now.checked_sub(Duration::from_millis(200)).unwrap();
    engine.command(
        Command::Play {
            voice,
            sound: 1,
            at: asked,
        },
        now,
    );
    assert_eq!(engine.voice_count(), 0);
}

#[test]
fn a_sound_a_little_late_still_plays() {
    let (mut engine, now) = engine(0.7);
    let voice = Cue::BoxHop.voices()[0];
    let asked = now.checked_sub(Duration::from_millis(30)).unwrap();
    engine.command(
        Command::Play {
            voice,
            sound: 1,
            at: asked,
        },
        now,
    );
    assert_eq!(engine.voice_count(), 1);
}

#[test]
fn a_late_request_still_plays_its_later_voices() {
    let (mut engine, now) = engine(0.7);
    let voice = Cue::BoxHop.voices()[0].delayed(0.15);
    let asked = now.checked_sub(Duration::from_millis(200)).unwrap();
    engine.command(
        Command::Play {
            voice,
            sound: 1,
            at: asked,
        },
        now,
    );
    assert_eq!(engine.voice_count(), 1);
}
