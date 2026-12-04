use super::*;

const RATE: f64 = 48_000.0;

#[test]
fn below_the_threshold_the_curve_is_straight() {
    assert!((curve(-30.0) + 30.0).abs() < 1e-12);
    assert!((curve(-14.0) + 14.0).abs() < 1e-12);
}

#[test]
fn above_the_knee_six_decibels_in_give_one_out() {
    let slope = curve(-2.0) - curve(-8.0);
    assert!((slope - 1.0).abs() < 1e-9);
}

#[test]
fn the_knee_is_continuous() {
    let below = curve(-8.000_001);
    let above = curve(-7.999_999);
    assert!((below - above).abs() < 1e-4);
    assert!(curve(-11.0) < -11.0 && curve(-11.0) > -14.0 + (-11.0 + 14.0) / 6.0);
}

#[test]
fn quiet_sounds_get_the_makeup_gain() {
    let mut limiter = Limiter::new(RATE);
    let [left, _] = limiter.next([0.01, 0.01]);
    let makeup = left / 0.01;
    assert!(makeup > 1.5 && makeup < 2.5, "{makeup}");
}

#[test]
fn a_loud_burst_is_held_down() {
    let mut limiter = Limiter::new(RATE);
    let mut last = [0.0; 2];
    for _ in 0..480 {
        last = limiter.next([1.0, -1.0]);
    }
    assert!(last[0] < 0.7 && last[1] > -0.7, "{last:?}");
    assert!(last[0] > 0.2);
}

#[test]
fn the_gain_comes_back_after_the_release() {
    let mut limiter = Limiter::new(RATE);
    for _ in 0..480 {
        limiter.next([1.0, 1.0]);
    }
    let held = limiter.next([0.01, 0.01])[0];
    for _ in 0..48_000 {
        limiter.next([0.01, 0.01]);
    }
    let released = limiter.next([0.01, 0.01])[0];
    assert!(released > held * 1.5, "{held} then {released}");
}
