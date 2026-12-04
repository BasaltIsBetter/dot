use std::time::Instant;

use winit::dpi::PhysicalSize;

use super::*;
use crate::canvas::Fit;
use crate::sessions::card::{Foot, State};

const OWN: Ink = Ink::Rgb([0xa9, 0x70, 0xff]);

fn card(name: &str, here: bool, state: State) -> Card {
    Card {
        name: name.to_owned(),
        here,
        state,
        foot: Foot::EMPTY,
        field: None,
        name_tint: None,
        colour: OWN,
        states: true,
    }
}

fn layout(width: u32, height: u32) -> Layout {
    let fit = Fit {
        size: 1.0,
        ..Fit::default()
    };
    Layout::fitted(PhysicalSize::new(width, height), 1.0, fit)
}

fn ribbon(cards: &[Card], layout: &Layout, now: Instant) -> Option<Ribbon> {
    Ribbon::of(cards, (&Stage::of(layout), layout), (None, OPAQUE), now)
}

fn names(ribbon: &Ribbon) -> Vec<String> {
    ribbon
        .overlay
        .iter()
        .map(|pane| {
            pane.lines[0]
                .line
                .spans
                .iter()
                .map(|span| span.text.as_str())
                .collect()
        })
        .collect()
}

#[test]
fn shows_nothing_beside_the_rail() {
    let cards = [card("Dot", true, State::Idle)];

    assert!(ribbon(&cards, &layout(1_200, 800), Instant::now()).is_none());
}

#[test]
fn names_each_session_on_one_line_at_the_top_and_switches_on_a_click() {
    let now = Instant::now();
    let cards = [
        card("Dot", true, State::Idle),
        card("Session 2", false, State::Writing),
        card("Session 3", false, State::Asking(now)),
    ];

    let ribbon = ribbon(&cards, &layout(1_000, 700), now).unwrap();

    assert_eq!(names(&ribbon), ["Dot", "Session 2 ●", "Session 3 ?"]);
    assert!(ribbon.pulses);
    assert!(ribbon.covers([500.0, 25.0]));
    assert!(!ribbon.covers([500.0, 26.0]));
    let second = ribbon.hits[1].0;
    let middle = [second[0] + second[2] / 2.0, 13.0];
    assert_eq!(ribbon.hit(middle), Some(Hit::Switch(1)));
    assert_eq!(ribbon.hit([999.0, 13.0]), None);
}

#[test]
fn leaves_out_the_sessions_past_the_window() {
    let now = Instant::now();
    let cards: Vec<Card> = (0..40)
        .map(|number| card(&format!("Session {number}"), number == 0, State::Idle))
        .collect();

    let ribbon = ribbon(&cards, &layout(1_000, 700), now).unwrap();

    assert!(ribbon.hits.len() < cards.len());
    assert!(
        ribbon
            .hits
            .iter()
            .all(|([left, _, width, _], _)| left + width <= 1_000.0 - 16.0)
    );
}

#[test]
fn covers_what_scrolls_under_it_and_fades_it_out_below() {
    let ribbon = ribbon(
        &[card("Dot", true, State::Idle)],
        &layout(1_000, 700),
        Instant::now(),
    )
    .unwrap();

    let ground = ribbon.veils[0];
    assert_eq!(
        [ground.top, ground.height, ground.width],
        [0.0, 26.0, 1_000.0]
    );
    let fade: Vec<&Rectangle> = ribbon
        .veils
        .iter()
        .filter(|veil| veil.top >= 26.0)
        .collect();
    assert_eq!(fade.len(), 24);
    assert!(fade[0].color.alpha > fade[23].color.alpha);
}

#[test]
fn ends_with_a_plus_that_opens_a_session() {
    let cards = [card("Dot", true, State::Idle)];

    let ribbon = ribbon(&cards, &layout(1_000, 700), Instant::now()).unwrap();

    let (plus, hit) = *ribbon.hits.last().unwrap();
    assert_eq!(hit, Hit::Open);
    let (tab, _) = ribbon.hits[0];
    assert!(plus[0] > tab[0] + tab[2]);
    assert_eq!([plus[2], plus[3]], [20.0, 20.0]);
    assert_eq!(
        ribbon.hit([plus[0] + 10.0, plus[1] + 10.0]),
        Some(Hit::Open)
    );
}

#[test]
fn leaves_room_for_the_window_buttons_before_the_first_tab() {
    let cards = [card("Dot", true, State::Idle)];

    let ribbon = ribbon(&cards, &layout(1_000, 700), Instant::now()).unwrap();

    let (tab, _) = ribbon.hits[0];
    assert!(tab[0] >= crate::shell::TITLE_BAR_BUTTONS.max(16.0));
}

#[test]
fn scrolls_to_keep_the_session_shown_in_sight() {
    let now = Instant::now();
    let cards: Vec<Card> = (0..40)
        .map(|number| card(&format!("Session {number}"), number == 35, State::Idle))
        .collect();

    let ribbon = ribbon(&cards, &layout(1_000, 700), now).unwrap();

    assert!(ribbon.hits.iter().any(|(_, hit)| *hit == Hit::Switch(35)));
    assert!(!ribbon.hits.iter().any(|(_, hit)| *hit == Hit::Switch(0)));
    let shown = names(&ribbon);
    assert!(shown.iter().any(|name| name == "Session 35"), "{shown:?}");
}
