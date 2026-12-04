use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

use dot_api::{Effort, Model, ReplyEvent};
use winit::dpi::PhysicalPosition;
use winit::keyboard::NamedKey;

use super::*;
use crate::app::tests::{
    RETINA, TestApp, act, canvas_of, chatting, connected_with_status, flow_texts, named, typed,
    until_replied,
};
use crate::event::WindowAction;
use crate::reply::tests::{ScriptedChat, wait_until};

const ORIGIN: [f32; 2] = [1_200.0, 700.0];

fn point(app: &mut TestApp, [x, y]: [f32; 2]) {
    act(
        app,
        WindowAction::Point(PhysicalPosition::new(f64::from(x), f64::from(y))),
    );
}

fn scale_of(app: &TestApp) -> f32 {
    app.layout(Instant::now()).scale()
}

fn toward(app: &TestApp, degrees: f32, points: f32) -> [f32; 2] {
    let radians = degrees.to_radians();
    let reach = points * scale_of(app);
    [
        radians.cos().mul_add(reach, ORIGIN[0]),
        radians.sin().mul_add(reach, ORIGIN[1]),
    ]
}

fn opened(app: &mut TestApp) {
    point(app, ORIGIN);
    act(app, WindowAction::PressRight);
}

fn overlay_texts(app: &TestApp) -> Vec<String> {
    canvas_of(app)
        .shown
        .overlay
        .iter()
        .flat_map(|pane| &pane.lines)
        .map(|placed| {
            placed
                .line
                .spans
                .iter()
                .map(|span| span.text.as_str())
                .collect()
        })
        .collect()
}

fn with_an_exchange() -> (TestApp, Arc<std::sync::atomic::AtomicU32>) {
    let chat = ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bonjour".into())],
        ..ScriptedChat::default()
    };
    let resets = Arc::clone(&chat.resets);
    let (mut app, receiver) = chatting(chat);
    act(&mut app, typed("Salut"));
    act(&mut app, named(NamedKey::Enter));
    until_replied(&mut app, &receiver);
    (app, resets)
}

#[test]
fn a_right_click_opens_the_wheel_under_the_pointer() {
    let mut app = connected_with_status();

    opened(&mut app);

    assert!(app.fan.is_some());
    let texts = overlay_texts(&app);
    assert!(texts.contains(&"⌫ fan-clear".to_owned()), "{texts:?}");
    assert!(texts.contains(&"◆ fan-model".to_owned()), "{texts:?}");
    assert_ne!(canvas_of(&app).shown.figures.len(), 0);
}

#[test]
fn the_pointer_is_live_while_the_wheel_is_open() {
    let mut app = connected_with_status();
    point(&mut app, ORIGIN);
    let resting = canvas_of(&app).pointer.unwrap();

    act(&mut app, WindowAction::PressRight);

    let live = canvas_of(&app).pointer.unwrap();
    assert_ne!(resting, live);
    let scale = to_f32(RETINA) * app.size();
    let at = PhysicalPosition::new(f64::from(ORIGIN[0]), f64::from(ORIGIN[1]));
    assert_eq!(live, Pointer::at(at, scale, true));
}

#[test]
fn the_pointer_gives_way_to_the_bar_once_a_scale_opens() {
    let mut app = connected_with_status();
    opened(&mut app);
    let inside = toward(&app, 50.0, 60.0);
    point(&mut app, inside);
    assert!(canvas_of(&app).pointer.is_some());

    let past = toward(&app, 0.0, 100.0);
    point(&mut app, past);

    assert!(app.fan.as_ref().is_some_and(Fan::shows_a_scale));
    assert_eq!(canvas_of(&app).pointer, None);
}

#[test]
fn a_wheel_released_in_place_stays_open_until_a_right_click() {
    let mut app = connected_with_status();
    opened(&mut app);

    act(&mut app, WindowAction::ReleaseRight);
    assert!(app.fan.is_some());

    act(&mut app, WindowAction::PressRight);
    assert!(app.fan.is_none());
    assert_eq!(canvas_of(&app).shown.overlay, []);
}

#[test]
fn escape_closes_the_wheel_and_keys_never_reach_the_prompter() {
    let mut app = connected_with_status();
    opened(&mut app);

    act(&mut app, typed("x"));
    act(&mut app, WindowAction::Commit("y".to_owned()));
    assert!(app.fan.is_some());
    act(&mut app, named(NamedKey::Escape));

    assert!(app.fan.is_none());
    assert!(app.sessions.active().conversation.is_untouched());
}

#[test]
fn a_left_click_in_the_middle_closes_the_wheel() {
    let mut app = connected_with_status();
    opened(&mut app);
    act(&mut app, WindowAction::ReleaseRight);

    act(&mut app, WindowAction::Press);

    assert!(app.fan.is_none());
}

#[test]
fn the_wheel_does_not_open_over_the_status_bar() {
    let mut app = connected_with_status();
    let floor = crate::conversation::Stage::of(&app.layout(Instant::now())).floor;

    point(&mut app, [ORIGIN[0], floor + 4.0]);
    act(&mut app, WindowAction::PressRight);

    assert!(app.fan.is_none());
}

#[test]
fn the_wheel_does_not_open_over_the_settings() {
    let mut app = connected_with_status();
    app.open_settings(None, false, Instant::now());

    opened(&mut app);

    assert!(app.fan.is_none());
}

#[test]
fn pulling_clear_past_the_circle_and_letting_go_clears_the_conversation() {
    let (mut app, resets) = with_an_exchange();
    assert!(flow_texts(&app).iter().any(|text| text.contains("Salut")));
    opened(&mut app);
    let past = toward(&app, -90.0, 110.0);

    point(&mut app, past);
    assert!(overlay_texts(&app).contains(&"fan-exchanges · fan-all".to_owned()));
    act(&mut app, WindowAction::ReleaseRight);

    assert!(app.fan.is_none());
    assert!(!app.sessions.active().conversation.has_exchanges());
    assert!(!flow_texts(&app).iter().any(|text| text.contains("Salut")));
    wait_until("Claude never forgot the conversation", || {
        resets.load(Ordering::Relaxed) == 1
    });
}

#[test]
fn letting_go_short_of_the_circle_keeps_the_conversation() {
    let (mut app, _) = with_an_exchange();
    opened(&mut app);

    let aimed = toward(&app, -90.0, 60.0);
    point(&mut app, aimed);
    act(&mut app, WindowAction::ReleaseRight);

    assert!(app.fan.is_none());
    assert!(app.sessions.active().conversation.has_exchanges());
}

#[test]
fn an_empty_conversation_cannot_be_cleared() {
    let mut app = connected_with_status();
    opened(&mut app);

    let aimed = toward(&app, -90.0, 110.0);
    point(&mut app, aimed);

    assert!(overlay_texts(&app).contains(&"fan-nothing-to-clear".to_owned()));
    act(&mut app, WindowAction::ReleaseRight);
    assert!(app.fan.is_none());
}

#[test]
fn picking_a_model_on_its_scale_tunes_the_shown_session_and_lights_the_bar() {
    let chat = ScriptedChat::default();
    let tunings = Arc::clone(&chat.tunings);
    let (mut app, _receiver) = chatting(chat);
    opened(&mut app);
    act(&mut app, WindowAction::ReleaseRight);
    let past = toward(&app, 180.0, 100.0);
    point(&mut app, past);
    assert!(overlay_texts(&app).contains(&"Opus 5.5 · fan-current".to_owned()));

    let step = 110.0 * scale_of(&app);
    point(&mut app, [past[0] - step, past[1]]);
    act(&mut app, WindowAction::Press);

    assert!(app.fan.is_none());
    assert_eq!(app.sessions.tuning().model, Model::SONNET_5_5);
    assert_eq!(app.settings.tuning.model, Model::SONNET_5_5);
    assert_eq!(app.tuned_heats(Instant::now())[0], u8::MAX);
    wait_until("the chat never heard of the new model", || {
        tunings.lock().unwrap().last().map(|tuning| tuning.model) == Some(Model::SONNET_5_5)
    });
}

#[test]
fn dragging_up_the_effort_scale_and_letting_go_thinks_more() {
    let mut app = connected_with_status();
    let before = app.sessions.tuning().effort;
    opened(&mut app);
    let past = toward(&app, 0.0, 100.0);
    point(&mut app, past);

    let step = 34.0 * scale_of(&app);
    point(&mut app, [past[0], past[1] - step]);
    act(&mut app, WindowAction::ReleaseRight);

    let after = app.sessions.tuning().effort;
    let place = |effort| {
        Effort::ALL
            .iter()
            .position(|level| *level == effort)
            .unwrap()
    };
    assert_eq!(place(after), place(before) + 1);
    assert_eq!(app.tuned_heats(Instant::now())[1], u8::MAX);
}

#[test]
fn letting_go_on_the_current_effort_changes_nothing() {
    let mut app = connected_with_status();
    let before = app.sessions.tuning();
    opened(&mut app);

    let aimed = toward(&app, 0.0, 100.0);
    point(&mut app, aimed);
    act(&mut app, WindowAction::ReleaseRight);

    assert!(app.fan.is_none());
    assert_eq!(app.sessions.tuning(), before);
    assert_eq!(app.tuned_heats(Instant::now()), [0, 0]);
}
