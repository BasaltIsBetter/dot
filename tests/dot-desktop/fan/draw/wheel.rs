use std::time::{Duration, Instant};

use dot_api::Text;
use dot_transcript::OPAQUE;

use dot_transcript::opacity;

use super::*;
use crate::canvas::Ring;
use crate::fan::draw::tests::{ORIGIN, drawn, fan_at, texts};
use crate::fan::wheel::point_at;

fn settled(now: Instant) -> Instant {
    now + Duration::from_secs(1)
}

fn inks(drawn: &crate::fan::draw::Drawn) -> Vec<(String, Ink)> {
    drawn
        .overlay
        .iter()
        .map(|pane| {
            let span = &pane.lines[0].line.spans[0];
            (span.text.clone(), span.ink)
        })
        .collect()
}

#[test]
fn draws_a_backdrop_two_circles_the_centre_and_four_labels() {
    let now = Instant::now();

    let shown = drawn(&fan_at(now, None), settled(now));

    let outlines: Vec<Outline> = shown.figures.iter().map(|figure| figure.outline).collect();
    assert_eq!(
        outlines[..4],
        [
            Outline::Disc {
                centre: ORIGIN,
                radius: 112.0
            },
            Outline::Ring(Ring::whole(ORIGIN, 24.0, 1.0)),
            Outline::Ring(Ring {
                dash: Some(3.0),
                ..Ring::whole(ORIGIN, 96.0, 1.0)
            }),
            Outline::Disc {
                centre: ORIGIN,
                radius: 2.5
            },
        ]
    );
    assert_eq!(shown.figures.len(), 8);
    assert_eq!(shown.figures[0].color, Paint::veil(230));
    assert!(
        shown.figures[4..]
            .iter()
            .all(|figure| matches!(figure.outline, Outline::Plate { .. })
                && figure.color == Paint::veil(OPAQUE))
    );
    assert_eq!(
        texts(&shown),
        ["⌫ fan-clear", "◇ fan-effort", "◆ fan-model", "◈ fan-skills"]
    );
}

#[test]
fn labels_sit_on_their_circle_anchored_away_from_the_centre() {
    let now = Instant::now();

    let shown = drawn(&fan_at(now, None), settled(now));

    let clear = &shown.overlay[0];
    let effort = &shown.overlay[1];
    let model = &shown.overlay[2];
    let up = point_at(ORIGIN, -90.0, 60.0);
    assert!(clear.left < up[0] && clear.left > up[0] - 100.0);
    assert!((effort.left - (point_at(ORIGIN, 0.0, 60.0)[0].round() + 3.0)).abs() < 1.0);
    assert!(model.left < point_at(ORIGIN, 180.0, 60.0)[0]);
}

#[test]
fn each_label_sits_on_a_plate_drawn_over_the_lines_it_crosses() {
    let now = Instant::now();
    let mut fan = fan_at(now, None);
    fan.move_to(point_at(ORIGIN, 0.0, 80.0), now);

    let shown = drawn(&fan, settled(now));

    let link = shown
        .figures
        .iter()
        .position(|figure| matches!(figure.outline, Outline::Segment { .. }))
        .unwrap();
    let plates: Vec<(usize, Outline)> = shown
        .figures
        .iter()
        .enumerate()
        .filter(|(_, figure)| matches!(figure.outline, Outline::Plate { .. }))
        .map(|(at, figure)| (at, figure.outline))
        .collect();
    assert_eq!(plates.len(), 5);
    assert!(plates.iter().all(|&(at, _)| at > link));
    for (&(_, plate), label) in plates.iter().zip(&shown.overlay) {
        let Outline::Plate {
            left,
            right,
            top,
            bottom,
        } = plate
        else {
            unreachable!()
        };
        let placed = &label.lines[0];
        assert!(label.left > left && label.left < right);
        assert!(placed.top >= top - 1.0 && placed.top < bottom);
    }
}

#[test]
fn the_aimed_sector_lights_and_turns_live_once_passed() {
    let now = Instant::now();
    let mut fan = fan_at(now, None);

    fan.move_to(point_at(ORIGIN, -90.0, 50.0), now);
    let aimed = drawn(&fan, settled(now));
    fan.move_to(point_at(ORIGIN, -90.0, 120.0), now);
    let passed = drawn(&fan, settled(now));

    assert_eq!(inks(&aimed)[0].1, Ink::Full);
    assert_eq!(inks(&aimed)[1].1, Ink::Secondary);
    assert_eq!(inks(&passed)[0].1, Ink::Live);
    let arc = |drawn: &crate::fan::draw::Drawn| {
        drawn
            .figures
            .iter()
            .find(|figure| matches!(figure.outline, Outline::Ring(Ring { arc: Some(_), .. })))
            .map(|figure| figure.color.ink)
    };
    assert_eq!(arc(&aimed), Some(Ink::Full));
    assert_eq!(arc(&passed), Some(Ink::Live));
    assert_eq!(passed.figures[2].color, Paint::ink(Ink::Live).faded(128));
    assert_eq!(passed.content, opacity(0.15));
}

#[test]
fn a_link_runs_from_the_dead_zone_to_the_hand() {
    let now = Instant::now();
    let mut fan = fan_at(now, None);
    let hand = point_at(ORIGIN, 0.0, 50.0);

    fan.move_to(hand, now);
    let shown = drawn(&fan, settled(now));

    let link = shown
        .figures
        .iter()
        .find_map(|figure| match figure.outline {
            Outline::Segment { from, to, .. } => Some((from, to, figure.color)),
            _ => None,
        })
        .unwrap();
    assert!((link.0[0] - (ORIGIN[0] + 24.0)).abs() < 0.01);
    assert_eq!(link.1, hand);
    assert_eq!(link.2, Paint::ink(Ink::Receding));
}

#[test]
fn no_link_inside_the_dead_zone() {
    let now = Instant::now();
    let mut fan = fan_at(now, None);

    fan.move_to(point_at(ORIGIN, 0.0, 20.0), now);
    let shown = drawn(&fan, settled(now));

    assert!(
        !shown
            .figures
            .iter()
            .any(|figure| matches!(figure.outline, Outline::Segment { .. }))
    );
}

#[test]
fn a_refused_sector_is_faint_has_no_arc_and_says_why() {
    let now = Instant::now();
    let mut fan = fan_at(now, Some(Text::FanNothingToClear));

    fan.move_to(point_at(ORIGIN, -90.0, 120.0), now);
    let shown = drawn(&fan, settled(now));

    assert_eq!(inks(&shown)[0].1, Ink::Faint);
    assert!(
        !shown
            .figures
            .iter()
            .any(|figure| matches!(figure.outline, Outline::Ring(Ring { arc: Some(_), .. })))
    );
    assert!(texts(&shown).contains(&"fan-nothing-to-clear".to_owned()));
}

#[test]
fn the_readout_says_what_each_gesture_will_do() {
    let now = Instant::now();
    let readout = |fan: &Fan| texts(&drawn(fan, settled(now))).get(4).cloned();
    let mut fan = fan_at(now, None);
    assert_eq!(readout(&fan), None);

    fan.release();
    assert_eq!(readout(&fan).as_deref(), Some("fan-right-click-closes"));

    fan.move_to(point_at(ORIGIN, -90.0, 50.0), now);
    assert_eq!(
        readout(&fan).as_deref(),
        Some("⌫ fan-clear · fan-pull-further")
    );

    fan.move_to(point_at(ORIGIN, -90.0, 120.0), now);
    assert_eq!(readout(&fan).as_deref(), Some("fan-exchanges · fan-all"));

    let mut fan = fan_at(now, None);
    fan.move_to(point_at(ORIGIN, 0.0, 50.0), now);
    assert_eq!(
        readout(&fan).as_deref(),
        Some("◇ fan-effort · fan-pass-the-circle")
    );

    fan.move_to(point_at(ORIGIN, 90.0, 50.0), now);
    assert_eq!(
        readout(&fan).as_deref(),
        Some("◈ fan-skills · fan-pass-the-circle")
    );
}

#[test]
fn the_count_of_what_clearing_forgets_is_in_full_ink() {
    let now = Instant::now();
    let mut fan = fan_at(now, None);

    fan.move_to(point_at(ORIGIN, -90.0, 120.0), now);
    let shown = drawn(&fan, settled(now));

    let readout = &shown.overlay[4].lines[0].line.spans;
    assert_eq!(readout[0].ink, Ink::Full);
    assert_eq!(readout[1].ink, Ink::Secondary);
    let plate = shown
        .figures
        .iter()
        .rev()
        .find_map(|figure| match figure.outline {
            Outline::Plate { .. } => Some(figure.color),
            _ => None,
        });
    assert_eq!(plate, Some(Paint::veil(OPAQUE)));
}

#[test]
fn anchors_follow_the_side_of_the_circle() {
    assert_eq!(anchor_for(0.0), Anchor::Start);
    assert_eq!(anchor_for(60.0), Anchor::Start);
    assert_eq!(anchor_for(-90.0), Anchor::Middle);
    assert_eq!(anchor_for(120.0), Anchor::End);
    assert_eq!(anchor_for(180.0), Anchor::End);
}
