use super::*;

const RATE: f64 = 48_000.0;

#[test]
fn a_weak_bed_clicks_five_times_a_second() {
    let mut train = Train::start((0.5, 0.0), 0.0, 0);
    let mut clicks = Vec::new();
    while let Some((_, at)) = train.click_before(48_000, RATE) {
        clicks.push(at);
    }
    assert_eq!(clicks, vec![0, 9_600, 19_200, 28_800, 38_400]);
}

#[test]
fn a_strong_bed_clicks_thirty_times_a_second() {
    let mut train = Train::start((0.5, 1.0), 0.0, 0);
    let count = std::iter::from_fn(|| train.click_before(48_000, RATE)).count();
    assert_eq!(count, 30);
}

#[test]
fn the_speed_counts_only_while_the_hand_moves() {
    let mut train = Train::start((0.5, 0.0), 0.0, 0);
    train.move_to((0.5, 0.0, 1.0), 0.0, 0);
    let (moving, _) = train.click_before(1, RATE).unwrap();
    assert!((moving.gain - 0.3).abs() < 1e-12);
    let (resting, _) = train.click_before(48_000, RATE).unwrap();
    assert!((resting.gain - 0.05).abs() < 1e-12);
}

#[test]
fn the_pitch_follows_the_position() {
    let mut train = Train::start((0.0, 0.0), 0.3, 0);
    let (low, _) = train.click_before(1, RATE).unwrap();
    train.move_to((1.0, 0.0, 0.0), 0.3, 0);
    let (high, _) = train.click_before(48_000, RATE).unwrap();
    assert!((low.frequency - 1_200.0).abs() < 1e-9);
    assert!((high.frequency - 3_600.0).abs() < 1e-9);
    assert_eq!(high.pan, Some(0.3));
}
