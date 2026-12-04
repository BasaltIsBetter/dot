use std::time::{Duration, Instant};

use dot_api::{Toggle, Volume};

use super::*;

fn volume(percent: u8) -> Volume {
    Volume::new(percent).unwrap()
}

pub(crate) fn played(commands: &[Command]) -> Vec<Voice> {
    commands
        .iter()
        .filter_map(|command| match command {
            Command::Play { voice, .. } => Some(*voice),
            _ => None,
        })
        .collect()
}

#[test]
fn the_gain_is_the_volume_over_a_hundred() {
    assert!((gain(Toggle::On, volume(70)) - 0.7).abs() < 1e-6);
    assert!((gain(Toggle::On, volume(5)) - 0.05).abs() < 1e-6);
    assert!((gain(Toggle::On, volume(100)) - 1.0).abs() < 1e-6);
    assert!(gain(Toggle::On, volume(0)).abs() < f32::EPSILON);
}

#[test]
fn sound_off_is_silent_whatever_the_volume() {
    assert!(gain(Toggle::Off, volume(70)).abs() < f32::EPSILON);
    assert!(gain(Toggle::Off, volume(100)).abs() < f32::EPSILON);
}

#[test]
fn the_output_hears_the_gain_at_once_and_at_each_change() {
    let mut sounds = Sounds::new(Vec::new(), (Toggle::On, volume(70)));
    sounds.tune(Toggle::Off, volume(70));
    sounds.tune(Toggle::On, volume(40));
    let gains: Vec<f32> = sounds
        .output()
        .iter()
        .filter_map(|command| match command {
            Command::Gain(gain) => Some(*gain),
            _ => None,
        })
        .collect();
    assert_eq!(gains.len(), 3);
    assert!((gains[0] - 0.7).abs() < 1e-6);
    assert!(gains[1].abs() < f32::EPSILON);
    assert!((gains[2] - 0.4).abs() < 1e-6);
}

#[test]
fn a_cue_plays_its_voices_panned_where_it_happens() {
    let mut sounds = Sounds::new(Vec::new(), (Toggle::On, volume(70)));
    sounds.play(Cue::HandOff, -0.5, Instant::now());
    let voices = played(sounds.output());
    assert_eq!(voices.len(), Cue::HandOff.voices().len());
    assert!(voices.iter().all(|voice| voice.pan == Some(-0.5)));
}

#[test]
fn nothing_plays_while_the_sound_is_off() {
    let mut sounds = Sounds::new(Vec::new(), (Toggle::Off, volume(70)));
    assert_eq!(sounds.play(Cue::Pin, 0.0, Instant::now()), None);
    sounds.write(3, 0.0, Instant::now());
    sounds.start_bed((0.5, 0.5), 0.0);
    assert_eq!(played(sounds.output()).len(), 0);
    assert_eq!(sounds.output().len(), 1);
}

#[test]
fn nothing_plays_at_a_silent_volume_until_it_rises() {
    let mut sounds = Sounds::new(Vec::new(), (Toggle::On, volume(0)));
    assert_eq!(sounds.play(Cue::Pin, 0.0, Instant::now()), None);
    sounds.write(3, 0.0, Instant::now());
    sounds.start_bed((0.5, 0.5), 0.0);
    assert_eq!(sounds.output().len(), 1);

    sounds.tune(Toggle::On, volume(5));
    assert!(sounds.play(Cue::Pin, 0.0, Instant::now()).is_some());
    assert_eq!(played(sounds.output()).len(), Cue::Pin.voices().len());
}

#[test]
fn lowering_the_volume_to_nothing_stops_the_bed() {
    let mut sounds = Sounds::new(Vec::new(), (Toggle::On, volume(70)));
    sounds.start_bed((0.5, 0.5), 0.0);
    sounds.tune(Toggle::On, volume(0));
    assert_eq!(sounds.output().last(), Some(&Command::Bed(Bed::Stop)));
}

#[test]
fn written_words_tick_at_the_writing_speed() {
    let mut sounds = Sounds::new(Vec::new(), (Toggle::On, volume(70)));
    sounds.write(2, 0.25, Instant::now());
    let voices = played(sounds.output());
    assert_eq!(voices.len(), 2);
    assert!((voices[0].gain - 0.085).abs() < 1e-12);
    assert!((voices[1].delay - 0.03).abs() < 1e-9);
}

#[test]
fn an_abandoned_backlog_is_cut() {
    let start = Instant::now();
    let mut sounds = Sounds::new(Vec::new(), (Toggle::On, volume(70)));
    sounds.write(7, 0.0, start);
    sounds.write(1, 0.0, start + Duration::from_millis(5));
    assert!(
        sounds
            .output()
            .iter()
            .any(|command| matches!(command, Command::Cut(_)))
    );
}

#[test]
fn revealed_boxes_cascade() {
    let now = Instant::now();
    let mut sounds = Sounds::new(Vec::new(), (Toggle::On, volume(70)));
    sounds.reveal(0, 0.0, now);
    sounds.reveal(1, 0.0, now);
    let voices = played(sounds.output());
    assert!((voices[1].delay - 0.045).abs() < 1e-9);
}

#[test]
fn turning_the_sound_off_stops_the_bed() {
    let mut sounds = Sounds::new(Vec::new(), (Toggle::On, volume(70)));
    sounds.start_bed((0.5, 0.5), 0.0);
    sounds.move_bed((0.6, 0.5, 1.0), 0.0, Instant::now());
    sounds.tune(Toggle::Off, volume(70));
    sounds.move_bed((0.6, 0.5, 1.0), 0.0, Instant::now());
    let beds: Vec<&Command> = sounds
        .output()
        .iter()
        .filter(|command| matches!(command, Command::Bed(_)))
        .collect();
    assert_eq!(beds.len(), 3);
    assert!(matches!(beds[2], Command::Bed(Bed::Stop)));
}

#[test]
fn a_sound_is_cut_by_its_own_number() {
    let mut sounds = Sounds::new(Vec::new(), (Toggle::On, volume(70)));
    let sound = sounds
        .play(Cue::HoldSweep { seconds: 0.4 }, 0.0, Instant::now())
        .unwrap();
    sounds.cut(sound);
    assert_eq!(sounds.output().last(), Some(&Command::Cut(sound)));
}

#[test]
fn pan_runs_from_left_to_right_across_the_window() {
    assert!((pan_at(0.0, 1000.0) + 1.0).abs() < 1e-9);
    assert!(pan_at(500.0, 1000.0).abs() < 1e-9);
    assert!((pan_at(1000.0, 1000.0) - 1.0).abs() < 1e-9);
    assert!((pan_at(5000.0, 1000.0) - 1.0).abs() < 1e-9);
    assert!(pan_at(10.0, 0.0).abs() < 1e-9);
}
