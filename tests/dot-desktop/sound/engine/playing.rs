use super::*;

const RATE: f64 = 48_000.0;

fn playing(voice: Voice) -> Playing {
    Playing::new(voice, (1, 0), RATE, 7)
}

fn frames(seconds: f64) -> u64 {
    seconds_to_frames(seconds, RATE)
}

#[test]
fn the_level_rises_in_a_straight_line_over_the_attack() {
    let voice = playing(Voice::tone(440.0, 0.1, 0.5).attack(0.01));
    assert!(voice.level(0.0).abs() < 1e-12);
    assert!((voice.level(0.005) - 0.25).abs() < 1e-12);
    assert!((voice.level(0.01) - 0.5).abs() < 1e-12);
}

#[test]
fn the_level_falls_exponentially_to_silence_over_the_decay() {
    let voice = playing(Voice::tone(440.0, 0.1, 0.5).attack(0.01));
    let halfway = voice.level(0.06);
    assert!((halfway - (0.5 * SILENCE).sqrt()).abs() < 1e-9);
    assert!((voice.level(0.11) - SILENCE).abs() < 1e-12);
    assert!((voice.level(5.0) - SILENCE).abs() < 1e-12);
}

#[test]
fn noise_and_tones_have_spaceships_default_attacks() {
    assert!((Voice::tone(440.0, 0.1, 1.0).attack_seconds() - 0.002).abs() < 1e-12);
    let noise = Voice::noise(Filter::Bandpass, 2000.0, 0.1, 1.0);
    assert!((noise.attack_seconds() - 0.001).abs() < 1e-12);
}

#[test]
fn a_voice_ends_twenty_milliseconds_after_its_envelope() {
    let voice = playing(Voice::tone(440.0, 0.1, 0.5));
    let end = frames(0.002 + 0.1 + 0.02);
    assert!(!voice.is_done(end - 1));
    assert!(voice.is_done(end));
}

#[test]
fn nothing_sounds_before_the_start() {
    let mut voice = Playing::new(Voice::tone(440.0, 0.1, 0.5), (1, 100), RATE, 7);
    assert!(voice.sample(99).abs() < f64::EPSILON);
}

#[test]
fn a_cut_voice_fades_out_in_twelve_milliseconds_without_a_click() {
    let mut voice = playing(Voice::tone(440.0, 1.0, 0.5).attack(0.001));
    let at = frames(0.1);
    let before: Vec<f64> = (0..at).map(|frame| voice.sample(frame)).collect();
    voice.cut(at);
    let after: Vec<f64> = (at..at + frames(0.08))
        .map(|frame| voice.sample(frame))
        .collect();
    let jump = (after[0] - before[before.len() - 1]).abs();
    assert!(jump < 0.05, "a jump of {jump} at the cut");
    let one_time_constant = usize::try_from(frames(CUT_SECONDS)).unwrap();
    let peak_after = after[one_time_constant..one_time_constant + 200]
        .iter()
        .fold(0.0f64, |peak, sample| peak.max(sample.abs()));
    assert!(peak_after < 0.5 * 0.4, "still {peak_after} after 12 ms");
    assert!(voice.is_done(at + frames(0.072)));
}

#[test]
fn a_voice_cut_before_it_starts_never_sounds() {
    let mut voice = Playing::new(Voice::tone(440.0, 0.1, 0.5), (1, 1_000), RATE, 7);
    voice.cut(10);
    assert!(voice.is_done(10));
    assert!(voice.sample(1_000).abs() < f64::EPSILON);
}

#[test]
fn a_sine_tone_has_its_frequency() {
    let mut voice = playing(Voice::tone(1_000.0, 0.5, 0.5).attack(0.001));
    let samples: Vec<f64> = (0..frames(0.1)).map(|frame| voice.sample(frame)).collect();
    let crossings = samples
        .windows(2)
        .filter(|pair| pair[0] <= 0.0 && pair[1] > 0.0)
        .count();
    assert!(
        (99..=101).contains(&crossings),
        "{crossings} rising crossings"
    );
}

#[test]
fn a_glide_falls_exponentially_to_its_target() {
    let voice = playing(Voice::tone(110.0, 0.06, 0.2).glide_to(60.0, 0.05));
    assert!((voice.frequency_at(0.0) - 110.0).abs() < 1e-9);
    assert!((voice.frequency_at(0.025) - 110.0 * (60.0f64 / 110.0).sqrt()).abs() < 1e-9);
    assert!((voice.frequency_at(0.05) - 60.0).abs() < 1e-9);
    assert!((voice.frequency_at(0.06) - 60.0).abs() < 1e-9);
}

#[test]
fn a_bandpass_keeps_its_band_and_drops_the_rest() {
    let mut band = Biquad::of(Filter::Bandpass, 2_400.0, 2.0, RATE);
    let mut far = Biquad::of(Filter::Bandpass, 2_400.0, 2.0, RATE);
    let energy = |filter: &mut Biquad, frequency: f64| {
        (0..4_800)
            .map(|frame| {
                let input = (TAU * frequency * f64::from(frame) / RATE).sin();
                filter.next(input).powi(2)
            })
            .skip(2_400)
            .sum::<f64>()
    };
    let inside = energy(&mut band, 2_400.0);
    let outside = energy(&mut far, 200.0);
    assert!(inside > 10.0 * outside, "{inside} against {outside}");
}

#[test]
fn a_highpass_drops_the_lows() {
    let mut low = Biquad::of(Filter::Highpass, 5_000.0, 2.0, RATE);
    let mut high = Biquad::of(Filter::Highpass, 5_000.0, 2.0, RATE);
    let energy = |filter: &mut Biquad, frequency: f64| {
        (0..4_800)
            .map(|frame| {
                filter
                    .next((TAU * frequency * f64::from(frame) / RATE).sin())
                    .powi(2)
            })
            .skip(2_400)
            .sum::<f64>()
    };
    assert!(energy(&mut high, 12_000.0) > 50.0 * energy(&mut low, 300.0));
}

#[test]
fn the_pan_is_equal_power_and_never_hard_sided() {
    let [left, right] = pan_gains(0.0);
    assert!((left - right).abs() < 1e-12);
    assert!((left.powi(2) + right.powi(2) - 1.0).abs() < 1e-12);
    let [left, right] = pan_gains(-1.0);
    assert!(right > 0.05 && left > right);
    assert_eq!(pan_gains(-4.0), pan_gains(-1.0));
}

#[test]
fn the_square_wave_is_band_limited_at_its_edges() {
    assert!((square(0.25, 0.01) - 1.0).abs() < 1e-12);
    assert!((square(0.75, 0.01) + 1.0).abs() < 1e-12);
    assert!(square(0.0, 0.01).abs() < 1.0);
    assert!(square(0.5, 0.01).abs() < 1.0);
}

#[test]
fn fm_bends_the_carrier() {
    let mut plain = playing(Voice::tone(1_000.0, 0.2, 0.5));
    let mut bent = playing(Voice::tone(1_000.0, 0.2, 0.5).fm(2.0));
    let differs =
        (0..frames(0.05)).any(|frame| (plain.sample(frame) - bent.sample(frame)).abs() > 1e-3);
    assert!(differs);
}
