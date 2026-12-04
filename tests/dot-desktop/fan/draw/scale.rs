use std::time::{Duration, Instant};

use dot_transcript::opacity;

use super::*;
use crate::fan::draw::Drawn;
use crate::fan::draw::tests::{ORIGIN, drawn, fan_at, texts};
use crate::fan::wheel::point_at;

fn settled(now: Instant) -> Instant {
    now + Duration::from_secs(1)
}

fn on_the_model_scale(now: Instant) -> (Fan, [f32; 2]) {
    let mut fan = fan_at(now, None);
    let past = point_at(ORIGIN, 180.0, 100.0);
    fan.move_to(past, now);
    (fan, past)
}

#[test]
fn a_model_scale_names_every_model_and_says_which_is_current() {
    let now = Instant::now();
    let (fan, _) = on_the_model_scale(now);

    let shown = drawn(&fan, settled(now));

    assert_eq!(
        texts(&shown),
        [
            "Haiku 5.5",
            "Sonnet 5.5",
            "Opus 5.5",
            "Fable 5.2",
            "Opus 5.5 · fan-current"
        ]
    );
    assert_eq!(shown.content, opacity(0.06));
}

#[test]
fn the_picked_model_is_live_and_the_current_one_full() {
    let now = Instant::now();
    let (mut fan, past) = on_the_model_scale(now);

    fan.move_to([past[0] + 110.0, past[1]], now);
    let shown = drawn(&fan, settled(now));

    let inks: Vec<Ink> = shown
        .overlay
        .iter()
        .map(|pane| pane.lines[0].line.spans[0].ink)
        .collect();
    assert_eq!(
        inks,
        [
            Ink::Secondary,
            Ink::Secondary,
            Ink::Full,
            Ink::Live,
            Ink::Full
        ]
    );
    assert_eq!(texts(&shown)[4], "Fable 5.2");
    let ticks: Vec<Ink> = shown
        .figures
        .iter()
        .filter(|figure| matches!(figure.outline, Outline::Segment { width, .. } if (width - 1.5).abs() < 0.01))
        .map(|figure| figure.color.ink)
        .collect();
    assert_eq!(ticks, [Ink::Live, Ink::Live, Ink::Live]);
}

fn segments_of(shown: &Drawn, wanted: f32) -> Vec<([f32; 2], [f32; 2], Ink)> {
    shown
        .figures
        .iter()
        .filter_map(|figure| match figure.outline {
            Outline::Segment { from, to, width } if (width - wanted).abs() < 0.01 => {
                Some((from, to, figure.color.ink))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn lights_the_steps_before_the_picked_one_and_leaves_the_rest_faint() {
    let now = Instant::now();
    let (fan, _) = on_the_model_scale(now);

    let shown = drawn(&fan, settled(now));

    let ticks: Vec<Ink> = segments_of(&shown, 1.5).iter().map(|tick| tick.2).collect();
    assert_eq!(ticks, [Ink::Live, Ink::Live, Ink::Faint]);
}

#[test]
fn the_hand_becomes_a_live_bar_on_the_picked_step_without_any_dot() {
    let now = Instant::now();
    let (fan, past) = on_the_model_scale(now);

    let shown = drawn(&fan, settled(now));

    let dots = shown
        .figures
        .iter()
        .filter(|figure| matches!(figure.outline, Outline::Disc { .. }))
        .count();
    assert_eq!(dots, 0);
    assert_eq!(
        segments_of(&shown, 2.5),
        [(
            [past[0], past[1] - 9.0],
            [past[0], past[1] + 9.0],
            Ink::Live
        )]
    );
}

#[test]
fn the_line_is_live_from_the_first_step_up_to_the_picked_one() {
    let now = Instant::now();
    let (mut fan, past) = on_the_model_scale(now);
    let first = [past[0] - 2.0 * 110.0, past[1]];

    let lines = |fan: &Fan| -> Vec<([f32; 2], [f32; 2], Ink)> {
        segments_of(&drawn(fan, settled(now)), 1.0)
    };

    assert_eq!(lines(&fan)[1], (first, past, Ink::Live));
    fan.move_to([past[0] + 110.0, past[1]], now);
    assert_eq!(
        lines(&fan)[1],
        (first, [past[0] + 110.0, past[1]], Ink::Live)
    );
    assert_eq!(lines(&fan)[0].2, Ink::Faint);
}

#[test]
fn an_effort_scale_is_live_from_its_lowest_level_at_the_bottom() {
    let now = Instant::now();
    let mut fan = fan_at(now, None);
    let past = point_at(ORIGIN, 0.0, 100.0);
    fan.move_to(past, now);

    let shown = drawn(&fan, settled(now));

    let (from, to, ink) = segments_of(&shown, 1.0)[1];
    assert_eq!(ink, Ink::Live);
    assert_eq!(to, past);
    assert!(from[1] > past[1], "{from:?} {past:?}");
}

#[test]
fn a_model_scale_sits_on_a_backdrop_with_its_readout_below() {
    let now = Instant::now();
    let (fan, past) = on_the_model_scale(now);

    let shown = drawn(&fan, settled(now));

    let Outline::Plate { top, bottom, .. } = shown.figures[0].outline else {
        panic!("the scale sits on a plate");
    };
    assert_eq!([top, bottom], [past[1] - 24.0, past[1] + 40.0]);
    assert_eq!(shown.figures[0].color, Paint::veil(235));
    let readout = shown.overlay.last().unwrap();
    assert!(readout.lines[0].top > past[1] + 40.0);
}

#[test]
fn an_effort_scale_writes_its_levels_left_of_the_line_and_its_readout_beside_the_hand() {
    let now = Instant::now();
    let mut fan = fan_at(now, None);
    let past = point_at(ORIGIN, 0.0, 100.0);
    fan.move_to(past, now);

    let shown = drawn(&fan, settled(now));

    let texts = texts(&shown);
    assert_eq!(texts[0], "◇ effort-max");
    assert_eq!(texts[4], "◇ effort-low");
    assert_eq!(texts[5], "◇ effort-high · fan-current");
    assert!(shown.overlay[0].left < past[0]);
    assert!(shown.overlay[5].left > past[0]);
}
