use super::*;

#[test]
fn the_bar_picks_the_nearest_step() {
    let bar = [100.0, 200.0];
    assert_eq!(option_at(100.0, bar, 21), 0);
    assert_eq!(option_at(240.0, bar, 21), 14);
    assert_eq!(option_at(244.0, bar, 21), 14);
    assert_eq!(option_at(300.0, bar, 21), 20);
}

#[test]
fn a_drag_past_either_end_holds_at_the_end() {
    let bar = [100.0, 200.0];
    assert_eq!(option_at(-50.0, bar, 21), 0);
    assert_eq!(option_at(900.0, bar, 21), 20);
}

#[test]
fn an_empty_bar_picks_the_first_step() {
    assert_eq!(option_at(120.0, [100.0, 0.0], 21), 0);
}

#[test]
fn the_fill_is_the_share_of_the_way() {
    assert!((fraction(14, 21) - 0.7).abs() < 1e-12);
    assert!(fraction(0, 21).abs() < 1e-12);
    assert!((fraction(3, 1) - 3.0).abs() < 1e-12);
}
