use std::time::{Duration, Instant};

use super::*;
use crate::fan::wheel::point_at;

const ORIGIN: [f32; 2] = [1_000.0, 600.0];

fn opening(clearing: Option<Text>) -> Opening {
    Opening {
        at: ORIGIN,
        room: [2_000.0, 1_200.0],
        scale: 1.0,
        model: Model::OPUS_5_5,
        effort: Effort::High,
        clearing,
    }
}

fn opened(now: Instant) -> Fan {
    Fan::open(opening(None), now)
}

fn toward(degrees: f32, distance: f32) -> [f32; 2] {
    point_at(ORIGIN, degrees, distance)
}

#[test]
fn a_wheel_released_where_it_opened_stays_open() {
    let now = Instant::now();
    let mut fan = opened(now);

    assert_eq!(fan.release(), Outcome::Kept);
    assert!(fan.sticky);
    assert_eq!(fan.release(), Outcome::Kept);
}

#[test]
fn a_click_in_the_middle_of_an_open_wheel_closes_it() {
    let now = Instant::now();
    let mut fan = opened(now);
    fan.release();

    assert_eq!(fan.press(), Outcome::Closed);
}

#[test]
fn releasing_past_the_circle_toward_clear_clears() {
    let now = Instant::now();
    let mut fan = opened(now);

    fan.move_to(toward(-90.0, 120.0), now);

    assert_eq!(fan.release(), Outcome::Clear);
}

#[test]
fn releasing_short_of_the_circle_does_nothing() {
    let now = Instant::now();
    let mut fan = opened(now);

    fan.move_to(toward(-90.0, 60.0), now);

    assert_eq!(fan.release(), Outcome::Closed);
}

#[test]
fn a_refused_clear_does_nothing_past_the_circle() {
    let now = Instant::now();
    let mut fan = Fan::open(opening(Some(Text::FanNothingToClear)), now);

    fan.move_to(toward(-90.0, 120.0), now);

    assert_eq!(fan.release(), Outcome::Closed);
}

#[test]
fn a_click_past_the_circle_of_an_open_wheel_clears() {
    let now = Instant::now();
    let mut fan = opened(now);
    fan.release();

    fan.move_to(toward(-90.0, 120.0), now);

    assert_eq!(fan.press(), Outcome::Clear);
}

#[test]
fn passing_the_circle_toward_the_model_opens_its_scale_on_the_current_model() {
    let now = Instant::now();
    let mut fan = opened(now);
    let past = toward(180.0, 100.0);

    fan.move_to(past, now);

    let (scale, at) = fan.menu.unwrap();
    assert_eq!(scale.dial, Dial::Model);
    assert_eq!(scale.current, 2);
    assert_eq!(scale.point(2), past);
    assert_eq!(at, now);
}

#[test]
fn passing_the_circle_toward_the_effort_opens_its_scale_on_the_current_effort() {
    let now = Instant::now();
    let mut fan = opened(now);

    fan.move_to(toward(0.0, 100.0), now);

    let (scale, _) = fan.menu.unwrap();
    assert_eq!(scale.dial, Dial::Effort);
    assert_eq!(scale.current, 2);
}

#[test]
fn passing_the_circle_toward_clear_opens_no_scale() {
    let now = Instant::now();
    let mut fan = opened(now);

    fan.move_to(toward(-90.0, 120.0), now);

    assert!(fan.menu.is_none());
}

#[test]
fn a_scale_once_open_stays_whatever_the_hand_does() {
    let now = Instant::now();
    let mut fan = opened(now);
    let past = toward(180.0, 100.0);
    fan.move_to(past, now);

    fan.move_to([past[0], ORIGIN[1] - 200.0], now);

    assert!(fan.menu.is_some());
    assert_eq!(fan.release(), Outcome::Closed);
}

#[test]
fn releasing_on_another_model_picks_it() {
    let now = Instant::now();
    let mut fan = opened(now);
    let past = toward(180.0, 100.0);
    fan.move_to(past, now);

    fan.move_to([past[0] - 110.0, past[1]], now);

    assert_eq!(fan.release(), Outcome::Model(Model::SONNET_5_5));
}

#[test]
fn clicking_on_more_effort_picks_it() {
    let now = Instant::now();
    let mut fan = opened(now);
    fan.release();
    let past = toward(0.0, 100.0);
    fan.move_to(past, now);

    fan.move_to([past[0], past[1] - 34.0], now);

    assert_eq!(fan.press(), Outcome::Effort(Effort::ExtraHigh));
}

#[test]
fn picking_the_current_value_changes_nothing() {
    let now = Instant::now();
    let mut fan = opened(now);
    fan.move_to(toward(0.0, 100.0), now);

    assert_eq!(fan.release(), Outcome::Closed);
}

#[test]
fn the_content_recedes_less_than_what_clearing_forgets_and_most_behind_a_scale() {
    let now = Instant::now();
    let mut fan = opened(now);
    assert!((fan.content_share(now) - 0.3).abs() < f64::EPSILON);

    fan.move_to(toward(-90.0, 120.0), now);
    assert!((fan.content_share(now) - 0.15).abs() < f64::EPSILON);

    let mut fan = opened(now);
    fan.move_to(toward(180.0, 100.0), now);
    assert!((fan.content_share(now) - 0.3).abs() < f64::EPSILON);
    let halfway = fan.content_share(now + Duration::from_millis(60));
    assert!((halfway - 0.18).abs() < 0.001, "{halfway}");
    let settled = fan.content_share(now + Duration::from_millis(500));
    assert!((settled - 0.06).abs() < 0.001, "{settled}");
}

#[test]
fn moves_while_it_fades_in_and_while_a_scale_opens() {
    let now = Instant::now();
    let mut fan = opened(now);
    let later = now + Duration::from_millis(120);

    assert!(fan.is_moving(now + Duration::from_millis(119)));
    assert!(!fan.is_moving(later));

    fan.move_to(toward(180.0, 100.0), later);
    assert!(fan.is_moving(later + Duration::from_millis(100)));
    assert!(!fan.is_moving(later + Duration::from_millis(120)));
}

#[test]
fn an_unknown_model_opens_its_scale_on_the_first_one() {
    let now = Instant::now();
    let unknown = Model {
        id: "claude-unknown",
        name: "Unknown",
        context_window: 1,
    };
    let mut fan = Fan::open(
        Opening {
            model: unknown,
            ..opening(None)
        },
        now,
    );

    fan.move_to(toward(180.0, 100.0), now);

    assert_eq!(fan.menu.unwrap().0.current, 0);
}

#[test]
fn passing_the_circle_toward_the_skills_opens_their_page() {
    let mut fan = opened(Instant::now());
    let [x, y] = ORIGIN;

    assert_eq!(fan.move_to([x, y + 50.0], Instant::now()), Outcome::Kept);
    assert_eq!(fan.move_to([x, y + 100.0], Instant::now()), Outcome::Skills);
    assert!(fan.menu.is_none());
}

#[test]
fn moving_without_passing_a_circle_keeps_the_wheel() {
    let mut fan = opened(Instant::now());
    let [x, y] = ORIGIN;

    assert_eq!(fan.move_to([x, y - 100.0], Instant::now()), Outcome::Kept);
    assert_eq!(fan.move_to([x + 100.0, y], Instant::now()), Outcome::Kept);
}
