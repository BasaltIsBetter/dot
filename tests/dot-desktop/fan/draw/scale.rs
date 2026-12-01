use std::time::{Duration, Instant};

use dot_transcript::opacity;

use super::*;
use crate::fan::draw::tests::{ORIGIN, drawn, fan_at, texts};
use crate::fan::wheel::point_at;

fn settled(now: Instant) -> Instant {
    now + Duration::from_secs(1)
}

fn on_the_model_scale(now: Instant) -> (Fan, [f32; 2]) {
    let mut fan = fan_at(now, None);
    let past = point_at(ORIGIN, 120.0, 100.0);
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
        .filter(|figure| matches!(figure.outline, Outline::Segment { width, .. } if width > 1.0))
        .map(|figure| figure.color.ink)
        .collect();
    assert_eq!(ticks, [Ink::Faint, Ink::Faint, Ink::Faint, Ink::Live]);
}

#[test]
fn the_current_model_has_its_dot_under_the_hand() {
    let now = Instant::now();
    let (fan, past) = on_the_model_scale(now);

    let shown = drawn(&fan, settled(now));

    let dots: Vec<[f32; 2]> = shown
        .figures
        .iter()
        .filter_map(|figure| match figure.outline {
            Outline::Disc { centre, radius } if (radius - 3.0).abs() < 0.01 => Some(centre),
            _ => None,
        })
        .collect();
    assert_eq!(dots, [past]);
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
    let past = point_at(ORIGIN, 60.0, 100.0);
    fan.move_to(past, now);

    let shown = drawn(&fan, settled(now));

    let texts = texts(&shown);
    assert_eq!(texts[0], "◇ effort-max");
    assert_eq!(texts[4], "◇ effort-low");
    assert_eq!(texts[5], "◇ effort-high · fan-current");
    assert!(shown.overlay[0].left < past[0]);
    assert!(shown.overlay[5].left > past[0]);
}
