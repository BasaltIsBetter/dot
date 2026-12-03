use std::time::Duration;

use super::*;
use crate::sessions::Foot;
use crate::sessions::card::Card;
use crate::sessions::rail::tests::{OWN, card};

#[test]
fn marks_each_state_with_its_glyph() {
    let at = Instant::now();
    let later = at + Duration::from_secs(3);
    let of = |here, state, now| {
        let glyph = glyph_of(&card("x", here, state, Foot::EMPTY), now);
        (glyph.text, glyph.ink, glyph.bold)
    };

    assert_eq!(of(true, State::Writing, at), ("◉", OWN, false));
    assert_eq!(of(true, State::Asking(at), at), ("◉", OWN, false));
    assert_eq!(of(true, State::Idle, at), ("◉", OWN, false));
    assert_eq!(of(false, State::Asking(at), at), ("?", OWN, true));
    assert_eq!(of(false, State::Writing, at), ("●", OWN, false));
    assert_eq!(of(false, State::Paused, at), ("‖", Ink::Secondary, false));
    assert_eq!(of(false, State::Unread(at), later), ("◆", Ink::Full, false));
    assert_eq!(of(false, State::Idle, at), ("○", Ink::Secondary, false));
}

#[test]
fn a_reply_just_finished_shows_a_green_tick_then_the_diamond() {
    let at = Instant::now();
    let mut finished = card("x", false, State::Unread(at), Foot::EMPTY);
    let glyph = |card: &Card, delay| glyph_of(card, at + Duration::from_millis(delay));

    assert_eq!(glyph(&finished, 0).text, "✓");
    assert_eq!(glyph(&finished, 2_599).ink, Ink::Rgb(GOOD));
    assert_eq!(glyph(&finished, 2_600).text, "◆");
    finished.states = false;
    assert_eq!(glyph(&finished, 0).ink, Ink::Full);
}

#[test]
fn colours_the_corners_by_state_and_pointer() {
    let now = Instant::now();
    let colour =
        |here, state, hovered, at| corner_colour(&card("x", here, state, Foot::EMPTY), hovered, at);

    assert_eq!(colour(true, State::Writing, false, now), Paint::ink(OWN));
    assert_eq!(colour(true, State::Idle, true, now), Paint::ink(OWN));
    assert_eq!(colour(false, State::Writing, true, now), Paint::ink(OWN));
    assert_eq!(
        colour(false, State::Asking(now), false, now),
        Paint::ink(OWN)
    );
    assert_eq!(colour(false, State::Idle, true, now), Paint::ink(Ink::Full));
    assert_eq!(
        colour(false, State::Paused, false, now),
        Paint::ink(Ink::Receding)
    );
    assert_eq!(
        colour(false, State::Unread(now), false, now).rgb(),
        Ink::Receding.rgb()
    );
}

#[test]
fn blinks_from_receding_to_full_ink_and_back_in_one_point_four_seconds() {
    let level = |milliseconds| grey(blinking(Duration::from_millis(milliseconds)), 0.0);

    assert_eq!(level(0), Ink::Receding.rgb()[0]);
    assert_eq!(level(700), Ink::Full.rgb()[0]);
    assert_eq!(level(1_400), Ink::Receding.rgb()[0]);
    let rising = level(350);
    assert!(rising > 102 && rising < 255, "{rising}");
}

#[test]
fn a_finished_reply_lights_its_corners_up_and_stretches_them_for_a_moment() {
    let at = Instant::now();
    let finished = card("x", false, State::Unread(at), Foot::EMPTY);
    let arm = |delay| {
        corner_arm(
            &finished,
            18.0,
            [300.0, 90.0],
            at + Duration::from_millis(delay),
        )
    };

    assert_eq!(arm(0), 18.0);
    assert!(arm(150) > 18.0);
    assert!(arm(900) - 18.0 < 0.5);
    assert_eq!(arm(2_000), 18.0);
    let lit = corner_colour(&finished, false, at + Duration::from_millis(200)).rgb()[0];
    assert!(lit > Ink::Receding.rgb()[0], "{lit}");
}

#[test]
fn a_question_closes_the_corners_into_a_frame() {
    let at = Instant::now();
    let asking = card("x", false, State::Asking(at), Foot::EMPTY);
    let arm = |delay| {
        corner_arm(
            &asking,
            18.0,
            [300.0, 90.0],
            at + Duration::from_millis(delay),
        )
    };

    assert_eq!(arm(0), 18.0);
    assert!(arm(200) > 18.0 && arm(200) < 151.0);
    assert_eq!(arm(520), 151.0);
    let shown = card("x", true, State::Asking(at), Foot::EMPTY);
    assert_eq!(corner_arm(&shown, 24.0, [300.0, 90.0], at), 24.0);
}

#[test]
fn tints_the_ground_of_a_card_that_asks_and_flashes_one_that_finished() {
    let at = Instant::now();
    let bounds = [10.0, 20.0, 300.0, 90.0];
    let ground = |state, delay| {
        ground_of(
            &card("x", false, state, Foot::EMPTY),
            bounds,
            at + Duration::from_millis(delay),
        )
    };

    let tint = ground(State::Asking(at), 5_000).expect("a tinted ground");
    assert_eq!(tint.color, Paint::shaded(OWN, 0, opacity(0.08)));
    assert_eq!([tint.left, tint.top, tint.width, tint.height], bounds);
    let flash = ground(State::Unread(at), 0).expect("a flash");
    assert_eq!(flash.color, Paint::shaded(Ink::Full, 0, opacity(0.12)));
    assert!(ground(State::Unread(at), 700).is_some());
    assert_eq!(ground(State::Unread(at), 1_400), None);
    assert_eq!(ground(State::Idle, 0), None);
    let shown = card("x", true, State::Asking(at), Foot::EMPTY);
    assert_eq!(ground_of(&shown, bounds, at), None);
}

#[test]
fn two_rings_spread_from_a_card_when_its_question_arrives() {
    let at = Instant::now();
    let bounds = [100.0, 200.0, 300.0, 90.0];
    let asking = card("x", false, State::Asking(at), Foot::EMPTY);
    let rings = |delay| rings_of(&asking, bounds, at + Duration::from_millis(delay));

    assert_eq!(rings(0).len(), 4);
    assert_eq!(rings(500).len(), 8);
    assert_eq!(rings(1_200).len(), 4);
    assert_eq!(rings(1_550).len(), 0);
    let start = rings(0);
    assert_eq!(
        [start[0].left, start[0].top, start[0].width],
        [100.0, 200.0, 300.0]
    );
    let spread = rings(1_000);
    assert!(spread[0].left < 100.0 && spread[0].top < 200.0);
    assert!(spread[0].width <= 300.0 * 1.18 + 1.0);
    assert!(spread[0].color.dim < start[0].color.dim);
    assert_eq!(
        rings_of(&card("x", false, State::Idle, Foot::EMPTY), bounds, at),
        Vec::new()
    );
}

#[test]
fn draws_the_plus_of_the_new_card_as_two_strokes() {
    let [across, down] = plus([50.0, 40.0], 10.0, Paint::ink(Ink::Receding));

    assert_eq!((across.width, across.height), (10.0, 1.0));
    assert_eq!((down.width, down.height), (1.0, 10.0));
    assert_eq!(across.top, 40.0);
    assert_eq!(down.left, 50.0);
}

#[test]
fn the_colour_of_a_card_that_asks_blinks_a_little() {
    let at = Instant::now();
    let asking = card("x", false, State::Asking(at), Foot::EMPTY);
    let ink = |delay| asking_ink(&asking, at + Duration::from_millis(delay));
    let Ink::Rgb(own) = OWN else {
        panic!("a colour of its own");
    };

    assert_eq!(ink(0), OWN);
    assert_eq!(
        ink(700),
        Ink::Rgb(own.map(|channel| to_level(f64::from(channel) * 0.45)))
    );
    assert_eq!(ink(1_400), OWN);
    assert_eq!(
        glyph_of(&asking, at + Duration::from_millis(700)).ink,
        ink(700)
    );
    assert_eq!(
        corner_colour(&asking, false, at + Duration::from_millis(700)),
        Paint::ink(ink(700))
    );
    let writing = card("x", false, State::Writing, Foot::EMPTY);
    assert_eq!(asking_ink(&writing, at), OWN);
}
