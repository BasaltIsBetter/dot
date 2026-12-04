use std::time::{Duration, Instant};

use super::*;
use crate::sessions::card::Foot;

const OWN: Ink = Ink::Rgb([0xa9, 0x70, 0xff]);

fn card(here: bool, state: State, states: bool) -> Card {
    Card {
        name: "Dot".to_owned(),
        here,
        state,
        foot: Foot::EMPTY,
        field: None,
        name_tint: None,
        colour: OWN,
        states,
    }
}

fn standing(here: bool, state: State, now: Instant) -> Standing {
    Standing::of(&card(here, state, true), now)
}

#[test]
fn lights_the_session_shown_whatever_it_does() {
    let now = Instant::now();

    assert_eq!(standing(true, State::Idle, now), Standing::Here);
    assert_eq!(standing(true, State::Writing, now), Standing::Here);
    assert_eq!(standing(true, State::Unread(now), now), Standing::Here);
    assert!(Standing::Here.is_lit());
    assert_eq!(Standing::Here.glyph(&card(true, State::Idle, true)), None);
}

#[test]
fn frames_a_session_that_waits_for_an_answer_with_a_bold_question_mark() {
    let now = Instant::now();
    let asking = card(false, State::Asking(now), true);

    assert_eq!(Standing::of(&asking, now), Standing::Asking);
    assert!(Standing::Asking.is_lit());
    let glyph = Standing::Asking.glyph(&asking).unwrap();
    assert_eq!((glyph.text, glyph.ink, glyph.bold), ("?", OWN, true));
    assert!(!glyph.pulses);
}

#[test]
fn pulses_a_dot_in_the_session_s_colour_while_it_writes() {
    let now = Instant::now();
    let writing = card(false, State::Writing, true);

    assert_eq!(Standing::of(&writing, now), Standing::Writing);
    assert!(!Standing::Writing.is_lit());
    let glyph = Standing::Writing.glyph(&writing).unwrap();
    assert_eq!((glyph.text, glyph.ink, glyph.pulses), ("●", OWN, true));
}

#[test]
fn ticks_a_reply_just_ended_in_green_then_marks_it_unread() {
    let ended = Instant::now();
    let done = card(false, State::Unread(ended), true);

    assert_eq!(Standing::of(&done, ended), Standing::Done);
    assert_eq!(
        Standing::of(&done, ended + Duration::from_millis(2_599)),
        Standing::Done
    );
    assert_eq!(
        Standing::of(&done, ended + Duration::from_millis(2_600)),
        Standing::Unread
    );
    let tick = Standing::Done.glyph(&done).unwrap();
    assert_eq!((tick.text, tick.ink), ("✓", Ink::Rgb(GOOD)));
    let unread = Standing::Unread.glyph(&done).unwrap();
    assert_eq!((unread.text, unread.ink), ("◆", Ink::Full));
}

#[test]
fn ticks_in_full_ink_when_the_colours_of_states_are_off() {
    let now = Instant::now();
    let done = card(false, State::Unread(now), false);

    let tick = Standing::Done.glyph(&done).unwrap();
    assert_eq!((tick.text, tick.ink), ("✓", Ink::Full));
}

#[test]
fn shows_nothing_beside_a_quiet_session_and_bars_a_paused_one() {
    let now = Instant::now();
    let idle = card(false, State::Idle, true);
    let paused = card(false, State::Paused, true);

    assert_eq!(Standing::of(&idle, now), Standing::Idle);
    assert_eq!(Standing::Idle.glyph(&idle), None);
    assert!(!Standing::Idle.is_lit());
    assert_eq!(Standing::of(&paused, now), Standing::Paused);
    assert_eq!(Standing::Paused.glyph(&paused).unwrap().text, "‖");
}
