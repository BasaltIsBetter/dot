use super::*;

const RATE: f64 = 48_000.0;

#[test]
fn the_room_lasts_point_nine_seconds_and_dies_out() {
    let mut random = Random::new(1);
    let noise = decaying_noise(43_200, &mut random);
    assert_eq!(noise.len(), 43_200);
    let head: f32 = noise[..4_800].iter().map(|sample| sample.abs()).sum();
    let tail: f32 = noise[38_400..].iter().map(|sample| sample.abs()).sum();
    assert!(tail < head / 100.0, "{tail} left against {head}");
}

#[test]
fn the_impulse_is_normalised_like_web_audio() {
    let flat = vec![vec![0.5f32; 1_000], vec![0.5f32; 1_000]];
    let scale = normalization(&flat, 44_100.0);
    let expected = 10f64.powf(-58.0 / 20.0) / 0.5;
    assert!((f64::from(scale) - expected).abs() < 1e-6);
    let at_48 = normalization(&flat, 48_000.0);
    assert!((f64::from(at_48) - expected * 44_100.0 / 48_000.0).abs() < 1e-6);
}

#[test]
fn a_silent_impulse_is_held_at_the_least_power() {
    let silent = vec![vec![0.0f32; 100]];
    let scale = normalization(&silent, 44_100.0);
    let expected = 10f64.powf(-58.0 / 20.0) / 0.000_125;
    assert!((f64::from(scale) - expected).abs() < 1e-3);
}

#[test]
fn a_click_rings_through_the_room_then_falls_silent() {
    let mut random = Random::new(1);
    let mut room = Room::new(RATE, &mut random);
    assert!(room.is_silent());
    let mut heard = Vec::new();
    heard.push(room.next([1.0, 1.0]));
    for _ in 0..48_000 {
        heard.push(room.next([0.0, 0.0]));
    }
    let loudest = heard
        .iter()
        .fold(0.0f32, |peak, [left, _]| peak.max(left.abs()));
    assert!(loudest > 1e-5);
    assert!(
        heard[..BLOCK]
            .iter()
            .all(|[left, right]| *left == 0.0 && *right == 0.0)
    );
    assert!(room.is_silent());
}

#[test]
fn the_room_matches_a_direct_convolution() {
    let mut random = Random::new(5);
    let mut room = Room::new(RATE, &mut random);
    let mut again = Random::new(5);
    let impulses = [0, 1].map(|_| decaying_noise(43_200, &mut again));
    let scale = normalization(&impulses, RATE);
    let input: Vec<f32> = (0..3 * BLOCK)
        .map(|index| if index % 97 == 0 { 0.5 } else { 0.0 })
        .collect();
    let out: Vec<[f32; 2]> = input
        .iter()
        .map(|sample| room.next([*sample, 0.0]))
        .collect();
    for index in [BLOCK + 10, 2 * BLOCK + 300] {
        let expected: f32 = (0..=index - BLOCK)
            .map(|tap| input[index - BLOCK - tap] * impulses[0][tap] * scale)
            .sum();
        assert!(
            (out[index][0] - expected).abs() < 1e-5,
            "{} against {expected}",
            out[index][0]
        );
        assert!(out[index][1].abs() < 1e-6);
    }
}
