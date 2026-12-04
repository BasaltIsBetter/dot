use super::*;
use crate::canvas::Paint;
use dot_transcript::Ink;

const ROOM: [f32; 2] = [100.0, 400.0];
const FADE: f32 = 24.0;

#[test]
fn stays_put_when_everything_fits() {
    let scroll = Scroll::of(ROOM, 250.0, Some([200.0, 240.0]), FADE);

    assert!((scroll.x(0.0) - 100.0).abs() < f32::EPSILON);
    assert!((scroll.shown([100.0, 110.0]) - 1.0).abs() < f32::EPSILON);
    assert!((scroll.shown([390.0, 400.0]) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn stays_at_the_start_while_the_active_tab_shows_and_fades_the_hidden_end() {
    let scroll = Scroll::of(ROOM, 600.0, Some([0.0, 80.0]), FADE);

    assert!((scroll.x(0.0) - 100.0).abs() < f32::EPSILON);
    assert!((scroll.shown([100.0, 110.0]) - 1.0).abs() < f32::EPSILON);
    assert!(scroll.shown([388.0, 398.0]) < 0.5);
    assert!(scroll.shown([388.0, 398.0]) > 0.0);
}

#[test]
fn scrolls_to_bring_the_active_tab_to_the_end_and_fades_both_hidden_sides() {
    let scroll = Scroll::of(ROOM, 900.0, Some([500.0, 560.0]), FADE);

    assert!((scroll.x(560.0) - 400.0).abs() < f32::EPSILON);
    assert!(scroll.shown([102.0, 108.0]) < 0.5);
    assert!(scroll.shown([388.0, 398.0]) < 0.5);
    assert!((scroll.shown([300.0, 310.0]) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn scrolls_no_further_than_the_end_of_the_tabs() {
    let scroll = Scroll::of(ROOM, 500.0, Some([480.0, 500.0]), FADE);

    assert!((scroll.x(500.0) - 400.0).abs() < f32::EPSILON);
    assert!((scroll.shown([390.0, 400.0]) - 1.0).abs() < f32::EPSILON);
    assert!(scroll.shown([102.0, 108.0]) < 0.5);
}

#[test]
fn hides_what_crosses_either_edge() {
    let scroll = Scroll::of(ROOM, 900.0, Some([500.0, 560.0]), FADE);

    assert!(scroll.shown([95.0, 105.0]).abs() < f32::EPSILON);
    assert!(scroll.shown([395.0, 405.0]).abs() < f32::EPSILON);
}

#[test]
fn cuts_a_rectangle_to_the_room_and_drops_one_outside() {
    let scroll = Scroll::of(ROOM, 900.0, Some([500.0, 560.0]), FADE);
    let paint = Paint::ink(Ink::Full);
    let mut crossing = crate::canvas::Rectangle {
        left: 50.0,
        top: 0.0,
        width: 200.0,
        height: 20.0,
        color: paint,
    };
    let mut outside = crate::canvas::Rectangle {
        left: 420.0,
        ..crossing
    };

    assert!(scroll.cut(&mut crossing));
    assert!(!scroll.cut(&mut outside));
    assert!((crossing.left - 100.0).abs() < f32::EPSILON);
    assert!((crossing.width - 150.0).abs() < f32::EPSILON);
}
