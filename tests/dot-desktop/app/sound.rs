use std::time::Instant;

use dot_api::{ReplyEvent, Toggle, ToolEnd, Volume};
use winit::keyboard::NamedKey;

use super::*;
use crate::app::tests::{TestApp, act, chatting, named, typed, until_replied};
use crate::reply::tests::ScriptedChat;
use crate::sound::{Command, Voice};

fn sounds_of(app: &TestApp) -> Vec<(u64, Vec<Voice>)> {
    let mut sounds: Vec<(u64, Vec<Voice>)> = Vec::new();
    for command in app.sounds.output() {
        let Command::Play { voice, sound, .. } = command else {
            continue;
        };
        let voice = Voice {
            pan: None,
            ..*voice
        };
        match sounds.last_mut() {
            Some((last, voices)) if last == sound => voices.push(voice),
            _ => sounds.push((*sound, vec![voice])),
        }
    }
    sounds
}

fn heard(app: &TestApp, cue: Cue) -> bool {
    sounds_of(app)
        .iter()
        .any(|(_, voices)| *voices == cue.voices())
}

fn forget_what_was_heard(app: &mut TestApp) {
    app.sounds.output_mut().clear();
}

#[test]
fn words_of_the_session_shown_tick() {
    let soundings = soundings(
        Heard::Words {
            count: 3,
            share: 0.5,
        },
        true,
    );
    assert_eq!(soundings, vec![Sounding::Write(3)]);
}

#[test]
fn a_session_out_of_sight_is_silent_but_for_its_end_and_its_questions() {
    assert_eq!(
        soundings(
            Heard::Words {
                count: 3,
                share: 0.5
            },
            false
        )
        .len(),
        0
    );
    assert_eq!(
        soundings(
            Heard::ToolStarted {
                index: 0,
                agent: true
            },
            false
        )
        .len(),
        0
    );
    assert_eq!(
        soundings(
            Heard::ToolEnded {
                failed: true,
                progress: 1.0
            },
            false
        )
        .len(),
        0
    );
    assert_eq!(
        soundings(Heard::Settled, false),
        vec![Sounding::Cue(Cue::Pin)]
    );
    assert_eq!(
        soundings(Heard::Asked, false),
        vec![Sounding::Cue(Cue::MenuReady)]
    );
}

#[test]
fn tools_reveal_climb_and_land() {
    assert_eq!(
        soundings(
            Heard::ToolStarted {
                index: 2,
                agent: false
            },
            true
        ),
        vec![Sounding::Reveal(2)]
    );
    assert_eq!(
        soundings(
            Heard::ToolStarted {
                index: 0,
                agent: true
            },
            true
        ),
        vec![Sounding::Reveal(0), Sounding::Cue(Cue::Spawn)]
    );
    assert_eq!(
        soundings(
            Heard::ToolEnded {
                failed: true,
                progress: 0.5
            },
            true
        ),
        vec![Sounding::Cue(Cue::MenuFailed)]
    );
    assert_eq!(
        soundings(
            Heard::ToolEnded {
                failed: false,
                progress: 0.5
            },
            true
        ),
        vec![Sounding::Cue(Cue::Realized { confidence: 0.5 })]
    );
}

#[test]
fn sending_a_prompt_hands_off_then_claude_writes_and_the_reply_lands() {
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bonjour à toi".into())],
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    assert!(heard(&app, Cue::HandOff));
    assert!(!heard(&app, Cue::Pin));

    until_replied(&mut app, &receiver);

    let ticks = sounds_of(&app)
        .iter()
        .flat_map(|(_, voices)| voices.clone())
        .filter(|voice| {
            (voice.frequency - 2_400.0).abs() < 1e-9 && (voice.decay - 0.003).abs() < 1e-12
        })
        .count();
    assert_eq!(ticks, 3);
    assert!(heard(&app, Cue::Pin));
}

#[test]
fn typing_makes_no_sound() {
    let (mut app, _receiver) = chatting(ScriptedChat::default());
    forget_what_was_heard(&mut app);
    act(&mut app, typed("hello world"));
    assert_eq!(sounds_of(&app).len(), 0);
}

#[test]
fn thinking_is_silent() {
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Thinking("Let me think about it".into())],
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    forget_what_was_heard(&mut app);
    until_replied(&mut app, &receiver);
    assert_eq!(sounds_of(&app).len(), 0);
}

#[test]
fn escape_collapses_a_live_reply() {
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bon".into())],
        waits_to_be_stopped: true,
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    let first = receiver
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    crate::app::tests::deliver(&mut app, first, Instant::now());

    act(&mut app, named(NamedKey::Escape));

    assert!(heard(&app, Cue::Collapse));
}

#[test]
fn a_session_finishing_out_of_sight_only_pins() {
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bonjour à toi".into())],
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    app.open_session();
    forget_what_was_heard(&mut app);

    while app.sessions.unread() == 0 {
        let delivery = receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        crate::app::tests::deliver(&mut app, delivery, Instant::now());
        crate::app::tests::settled(&mut app);
    }

    let sounds = sounds_of(&app);
    assert_eq!(sounds.len(), 1, "{sounds:?}");
    assert_eq!(sounds[0].1, Cue::Pin.voices());
}

#[test]
fn a_failing_tool_sounds_its_failure() {
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![
            ReplyEvent::ToolStarted {
                id: "t".into(),
                tool: dot_api::ToolUse {
                    kind: dot_api::ToolKind::Run,
                    subject: "false".into(),
                },
            },
            ReplyEvent::ToolEnded {
                id: "t".into(),
                end: ToolEnd::Failed,
            },
        ],
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    until_replied(&mut app, &receiver);
    assert!(heard(&app, Cue::MenuFailed));
    assert!(heard(&app, Cue::BoxRevealed { index: 0 }));
}

#[test]
fn opening_and_closing_the_settings_grab_and_release() {
    let (mut app, _receiver) = chatting(ScriptedChat::default());
    let now = Instant::now();
    app.open_settings(None, false, now);
    assert!(heard(&app, Cue::KnobGrab));
    app.close_settings(now);
    assert!(heard(&app, Cue::KnobRelease));
}

#[test]
fn turning_the_sound_back_on_plays_menu_ready() {
    let (mut app, _receiver) = chatting(ScriptedChat::default());
    let now = Instant::now();
    app.open_settings(Some(crate::settings::Setting::Sound), false, now);
    act(&mut app, named(NamedKey::ArrowRight));
    assert_eq!(app.settings.sound, Toggle::Off);
    forget_what_was_heard(&mut app);

    act(&mut app, named(NamedKey::ArrowLeft));

    assert_eq!(app.settings.sound, Toggle::On);
    assert!(heard(&app, Cue::MenuReady));
}

#[test]
fn each_volume_step_sounds_at_its_new_volume() {
    let (mut app, _receiver) = chatting(ScriptedChat::default());
    let now = Instant::now();
    app.open_settings(Some(crate::settings::Setting::Volume), false, now);
    forget_what_was_heard(&mut app);

    act(&mut app, named(NamedKey::ArrowRight));

    assert_eq!(app.settings.volume, Volume::new(75).unwrap());
    let output = app.sounds.output();
    let gain = output
        .iter()
        .position(|command| *command == Command::Gain(0.75));
    let played = output
        .iter()
        .position(|command| matches!(command, Command::Play { .. }));
    assert!(
        gain.is_some() && played.is_some() && gain < played,
        "{output:?}"
    );
    let expected = Cue::Graduation {
        fraction: 0.75,
        is_major: false,
    }
    .voices();
    assert!(
        heard(
            &app,
            Cue::Graduation {
                fraction: 0.75,
                is_major: false
            }
        ),
        "{expected:?}"
    );
}

#[test]
fn the_volume_steps_back_to_its_default_with_a_major_graduation() {
    let (mut app, _receiver) = chatting(ScriptedChat::default());
    let now = Instant::now();
    app.open_settings(Some(crate::settings::Setting::Volume), false, now);
    act(&mut app, named(NamedKey::ArrowRight));
    forget_what_was_heard(&mut app);

    act(&mut app, named(NamedKey::ArrowLeft));

    assert!(heard(
        &app,
        Cue::Graduation {
            fraction: 0.7,
            is_major: true
        }
    ));
}

#[test]
fn a_silenced_window_plays_nothing() {
    let (mut app, _receiver) = chatting(ScriptedChat::default());
    let now = Instant::now();
    app.open_settings(Some(crate::settings::Setting::Sound), false, now);
    act(&mut app, named(NamedKey::ArrowRight));
    forget_what_was_heard(&mut app);
    app.close_settings(now);
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    assert_eq!(sounds_of(&app).len(), 0);
}

#[test]
fn a_new_session_spawns_and_switching_hops() {
    let (mut app, _receiver) = chatting(ScriptedChat::default());
    let now = Instant::now();
    app.open_session();
    app.switch_session(0, [100.0, 100.0], now);
    assert!(heard(&app, Cue::BoxHop));
    forget_what_was_heard(&mut app);
    app.switch_session(0, [100.0, 100.0], now);
    assert_eq!(sounds_of(&app).len(), 0);
}
