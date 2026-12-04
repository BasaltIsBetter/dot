use super::*;

const CENTS: f64 = 1e-2;

fn close(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < CENTS
}

#[test]
fn note_zero_is_e4_and_five_steps_make_an_octave() {
    assert!(close(note(0), 329.63));
    assert!(close(note(5), 659.26));
    assert!(close(note(10), 1318.52));
    assert!(close(note(15), 2637.04));
}

#[test]
fn notes_follow_the_e_major_pentatonic_scale() {
    let ratios: Vec<f64> = (0..5).map(|degree| note(degree) / note(0)).collect();
    let expected = [1.0, 9.0 / 8.0, 5.0 / 4.0, 3.0 / 2.0, 5.0 / 3.0];
    for (ratio, expected) in ratios.iter().zip(expected) {
        assert!((ratio - expected).abs() < 1e-12, "{ratio} for {expected}");
    }
}

#[test]
fn negative_degrees_go_down_the_same_scale() {
    assert!(close(note(-5), 164.815));
    assert!(close(note(-1), 329.63 / 2.0 * 5.0 / 3.0));
}

#[test]
fn the_word_tick_is_spaceships_band_at_2400_hz() {
    let tick = word_tick(1.0, 0.5);
    assert_eq!(tick.filter, Some(Filter::Bandpass));
    assert!(close(tick.frequency, 2400.0));
    assert!((tick.gain - 0.1 * 0.85).abs() < 1e-12);
    assert!(close(tick.q, 2.0));
    assert!(close(tick.decay, 0.003));
}

#[test]
fn a_tick_going_back_is_lower_and_a_fast_one_softer() {
    assert!(close(word_tick(-1.0, 0.0).frequency, 1800.0));
    assert!((word_tick(1.0, 0.0).gain - 0.1).abs() < 1e-12);
    assert!((word_tick(1.0, 5.0).gain - 0.07).abs() < 1e-12);
}

#[test]
fn menu_ready_is_an_fm_blip_on_e7() {
    let voices = Cue::MenuReady.voices();
    assert_eq!(voices.len(), 1);
    assert!(close(voices[0].frequency, note(15)));
    assert_eq!(voices[0].index, Some(2.0));
}

#[test]
fn pin_resolves_upward_without_the_travel_delay() {
    let voices = Cue::Pin.voices();
    assert!(close(voices[0].frequency, note(13)));
    assert!(close(voices[1].frequency, note(15)));
    assert!(close(voices[0].delay, 0.0));
    assert!(close(voices[1].delay, 0.07));
}

#[test]
fn boxes_revealed_climb_and_stop_climbing_after_the_sixth() {
    let pitch = |index| Cue::BoxRevealed { index }.voices()[0].frequency;
    assert!(pitch(1) > pitch(0));
    assert!(close(pitch(5), note(18)));
    assert!(close(pitch(9), pitch(5)));
}

#[test]
fn realized_rises_with_confidence() {
    let pitch = |confidence| Cue::Realized { confidence }.voices()[0].frequency;
    assert!(close(pitch(0.0), note(5)));
    assert!(close(pitch(1.0), note(15)));
    assert!(close(pitch(4.0), note(15)));
}

#[test]
fn a_major_graduation_is_louder_and_clicks() {
    let minor = Cue::Graduation {
        fraction: 0.5,
        is_major: false,
    }
    .voices();
    let major = Cue::Graduation {
        fraction: 0.5,
        is_major: true,
    }
    .voices();
    assert_eq!(minor.len(), 1);
    assert_eq!(major.len(), 2);
    assert!(major[0].gain > minor[0].gain);
    assert!(close(minor[0].frequency, 660.0));
}

#[test]
fn the_ruler_has_a_body_only_at_full_strength() {
    assert_eq!(Cue::Ruler { step: 1, steps: 3 }.voices().len(), 1);
    let full = Cue::Ruler { step: 3, steps: 3 }.voices();
    assert_eq!(full.len(), 2);
    assert!(close(full[1].frequency, 110.0));
    assert!((full[0].gain - 0.36).abs() < 1e-12);
}

#[test]
fn the_hold_sweep_ends_on_a_thump_that_glides_down() {
    let voices = Cue::HoldSweep { seconds: 0.5 }.voices();
    assert_eq!(voices.len(), 7);
    let thump = voices[5];
    assert_eq!(thump.glide_to, Some(60.0));
    assert!(close(thump.delay, 0.5));
    assert!(voices.iter().all(|voice| voice.wet > 0.0));
    assert!(
        voices[..5]
            .windows(2)
            .all(|pair| pair[0].delay < pair[1].delay)
    );
}

#[test]
fn every_cue_has_audible_voices() {
    let cues = [
        Cue::KnobHover,
        Cue::KnobGrab,
        Cue::KnobRelease,
        Cue::Spawn,
        Cue::Remove,
        Cue::Collapse,
        Cue::MenuFailed,
        Cue::Candidate { index: 2 },
        Cue::Take,
        Cue::Sector { index: 4 },
        Cue::HandOff,
        Cue::BoxHover,
        Cue::BoxGrab,
        Cue::BoxHop,
        Cue::BoxDrop,
        Cue::BoxCreate,
    ];
    for cue in cues {
        let voices = cue.voices();
        assert!(!voices.is_empty(), "{cue:?}");
        assert!(
            voices
                .iter()
                .all(|voice| voice.gain > 0.0 && voice.decay > 0.0),
            "{cue:?}"
        );
    }
}

#[test]
fn a_huge_index_stays_a_finite_note() {
    let pitch = Cue::Candidate { index: usize::MAX }.voices()[1].frequency;
    assert!(pitch.is_finite());
}

#[test]
fn the_bed_clicks_faster_the_stronger_and_louder_the_faster() {
    assert!(close(bed_rate(0.0), 5.0));
    assert!(close(bed_rate(1.0), 30.0));
    assert!(close(bed_click(0.5, 0.0).frequency, 2400.0));
    assert!((bed_click(0.0, 1.0).gain - 0.3).abs() < 1e-12);
}
