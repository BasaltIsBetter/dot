use std::time::Duration;

use std::sync::Arc;
use std::sync::mpsc::Receiver;

use dot_api::{Action, Decision, Detail, Permission, ReplyEvent, ToolEnd, ToolKind, ToolUse};
use winit::keyboard::NamedKey;

use super::*;
use crate::app::tests::{
    TestApp, act, chatting, chatting_with_choices, choices_with, deliver, flow_texts, named,
    settled, shown_strip, typed, until_replied,
};
use crate::event::{Delivery, WindowAction};
use crate::reply::tests::ScriptedChat;
use crate::settings::tests::MemoryPreferences;

const PATIENCE: Duration = Duration::from_secs(5);

#[test]
fn claude_s_reply_streams_in_then_counts_in_the_status_bar() {
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![
            ReplyEvent::Thinking("Hm.".into()),
            ReplyEvent::Text("Bonjour".into()),
        ],
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));

    until_replied(&mut app, &receiver);
    settled(&mut app);

    assert_eq!(
        flow_texts(&app),
        vec![
            "› hello",
            "Hm.",
            "Bonjour",
            "›",
            "suggestion-explain-project"
        ]
    );
    let strip = shown_strip(&app);
    assert!(strip.contains(" 1k/1.0M"), "{strip}");
    assert!(
        strip.contains("cost-dollars 0decimal-separator03"),
        "{strip}"
    );
}

#[test]
fn a_failed_reply_ends_with_its_notice() {
    let (mut app, receiver) = chatting(ScriptedChat {
        failure: Some(ReplyFailure::Overloaded),
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));

    until_replied(&mut app, &receiver);
    settled(&mut app);

    assert_eq!(
        flow_texts(&app),
        vec![
            "› hello",
            "reply-overloaded",
            "›",
            "suggestion-explain-project"
        ]
    );
}

#[test]
fn escape_stops_claude_at_once() {
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bon".into())],
        waits_to_be_stopped: true,
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    let first = receiver.recv_timeout(PATIENCE).unwrap();
    deliver(&mut app, first, Instant::now());

    act(&mut app, named(NamedKey::Escape));
    settled(&mut app);

    assert_eq!(
        flow_texts(&app),
        vec![
            "› hello",
            "Bon",
            "reply-stopped",
            "›",
            "suggestion-explain-project"
        ]
    );
}

fn asking_chat() -> ScriptedChat {
    ScriptedChat {
        asks: vec![Permission {
            tool_id: "t1".to_owned(),
            action: Action::Change {
                path: "src/lib.rs".to_owned(),
            },
        }],
        pieces: vec![
            ReplyEvent::ToolStarted {
                id: "t1".to_owned(),
                tool: ToolUse {
                    kind: ToolKind::Edit,
                    subject: "src/lib.rs".to_owned(),
                },
            },
            ReplyEvent::ToolEnded {
                id: "t1".to_owned(),
                end: ToolEnd::Done(Detail::Changes {
                    added: 3,
                    removed: 1,
                }),
            },
        ],
        ..ScriptedChat::default()
    }
}

fn asked(app: &mut TestApp, receiver: &Receiver<Delivery>) -> Instant {
    act(app, typed("fix it"));
    act(app, named(NamedKey::Enter));
    let asked_at = Instant::now();
    deliver(app, receiver.recv_timeout(PATIENCE).unwrap(), asked_at);
    asked_at
}

#[test]
fn return_lets_claude_change_the_file_then_the_status_bar_counts_the_lines() {
    let chat = asking_chat();
    let decisions = Arc::clone(&chat.decisions);
    let (mut app, receiver) = chatting(chat);
    let asked_at = asked(&mut app, &receiver);
    let question = flow_texts(&app);

    app.handle(named(NamedKey::Enter), asked_at);
    let answered_too_soon = !decisions.lock().unwrap().is_empty();
    app.handle(
        named(NamedKey::Enter),
        asked_at + Duration::from_millis(300),
    );
    until_replied(&mut app, &receiver);
    settled(&mut app);

    assert!(
        question.contains(&"› permission-change".to_owned()),
        "{question:?}"
    );
    assert!(!answered_too_soon);
    assert_eq!(*decisions.lock().unwrap(), [Decision::Allow]);
    let strip = shown_strip(&app);
    assert!(strip.contains("+3/−1"), "{strip}");
}

#[test]
fn escape_refuses_without_stopping_the_reply() {
    let chat = asking_chat();
    let decisions = Arc::clone(&chat.decisions);
    let (mut app, receiver) = chatting(chat);
    let asked_at = asked(&mut app, &receiver);

    app.handle(
        named(NamedKey::Escape),
        asked_at + Duration::from_millis(300),
    );
    until_replied(&mut app, &receiver);
    settled(&mut app);

    assert_eq!(*decisions.lock().unwrap(), [Decision::Deny]);
    assert_eq!(
        flow_texts(&app).last().map(String::as_str),
        Some("suggestion-explain-project")
    );
    assert!(!flow_texts(&app).contains(&"reply-stopped".to_owned()));
}

fn prompts_seen(prompts: &Arc<std::sync::Mutex<Vec<String>>>, count: usize) -> Vec<String> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let seen = prompts.lock().unwrap().clone();
        if seen.len() >= count || Instant::now() > deadline {
            return seen;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_reply_that_ends_in_the_session_shown_leaves_nothing_to_read() {
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bonjour".into())],
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));

    until_replied(&mut app, &receiver);

    assert_eq!(app.sessions.unread(), 0);
}

#[test]
fn a_prompt_queued_during_a_reply_is_sent_once_it_ends() {
    let prompts = Arc::default();
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bonjour".into())],
        prompts: Arc::clone(&prompts),
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    act(&mut app, typed("next"));
    act(&mut app, named(NamedKey::Enter));

    until_replied(&mut app, &receiver);

    assert_eq!(prompts_seen(&prompts, 2), ["hello", "next"]);
}

#[test]
fn a_prompt_queued_during_a_reply_is_sent_while_the_window_is_hidden() {
    let prompts = Arc::default();
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text(
            "Bonjour, voici une réponse assez longue pour attendre dans la file.".into(),
        )],
        prompts: Arc::clone(&prompts),
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    act(&mut app, typed("next"));
    act(&mut app, named(NamedKey::Enter));
    act(&mut app, WindowAction::Hide);
    let painted = crate::app::tests::canvas_of(&app).paint_count;

    while prompts.lock().unwrap().len() < 2 {
        let delivery = receiver.recv_timeout(PATIENCE).unwrap();
        app.deliver(delivery, Instant::now());
    }

    assert_eq!(prompts_seen(&prompts, 2), ["hello", "next"]);
    assert_eq!(crate::app::tests::canvas_of(&app).paint_count, painted);
}

#[test]
fn a_piece_of_a_session_out_of_sight_asks_for_no_frame_but_a_wake_soon() {
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bonjour".into())],
        waits_to_be_stopped: true,
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    app.open_session();
    let delivery = loop {
        let delivery = receiver.recv_timeout(PATIENCE).unwrap();
        if matches!(&delivery, Delivery::Reply(_, news) if news.is_a_piece()) {
            break delivery;
        }
        app.deliver(delivery, Instant::now());
    };
    let now = Instant::now();
    app.wake_at = None;
    if let Some(canvas) = app.canvas.as_mut() {
        canvas.frames_requested = 0;
    }

    app.deliver(delivery, now);

    assert_eq!(crate::app::tests::canvas_of(&app).frames_requested, 0);
    assert_eq!(app.wake_at, Some(now + Duration::from_millis(100)));
    app.sessions.stop_all();
}

#[test]
fn escape_once_claude_finished_shows_the_end_and_sends_the_queue_without_stopping_it() {
    let prompts = Arc::default();
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text(
            "Bonjour, voici une réponse assez longue pour attendre dans la file.".into(),
        )],
        prompts: Arc::clone(&prompts),
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    act(&mut app, typed("next"));
    act(&mut app, named(NamedKey::Enter));
    loop {
        let delivery = receiver.recv_timeout(PATIENCE).unwrap();
        let ended = matches!(&delivery, Delivery::Reply(_, news) if !news.is_a_piece());
        app.deliver(delivery, Instant::now());
        if ended {
            break;
        }
    }
    let waiting = app.sessions.active().conversation.is_live();

    act(&mut app, named(NamedKey::Escape));
    until_replied(&mut app, &receiver);

    assert!(waiting);
    assert_eq!(prompts_seen(&prompts, 2), ["hello", "next"]);
    assert!(!flow_texts(&app).contains(&"reply-stopped".to_owned()));
}

#[test]
fn a_note_during_a_pause_stops_the_reply_and_asks_claude_again() {
    let prompts = Arc::default();
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bon".into())],
        waits_to_be_stopped: true,
        prompts: Arc::clone(&prompts),
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    let first = receiver.recv_timeout(PATIENCE).unwrap();
    deliver(&mut app, first, Instant::now());

    act(&mut app, named(NamedKey::Tab));
    act(&mut app, typed("shorter"));
    act(&mut app, named(NamedKey::Enter));

    assert_eq!(prompts_seen(&prompts, 2), ["hello", "shorter"]);
    act(&mut app, named(NamedKey::Escape));
}

#[test]
fn a_piece_of_the_shown_session_asks_for_a_frame_at_once() {
    let (mut app, receiver) = chatting(ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bonjour".into())],
        waits_to_be_stopped: true,
        ..ScriptedChat::default()
    });
    act(&mut app, typed("hello"));
    act(&mut app, named(NamedKey::Enter));
    let delivery = loop {
        let delivery = receiver.recv_timeout(PATIENCE).unwrap();
        if matches!(&delivery, Delivery::Reply(_, news) if news.is_a_piece()) {
            break delivery;
        }
        app.deliver(delivery, Instant::now());
    };
    let now = Instant::now();
    app.wake_at = None;
    if let Some(canvas) = app.canvas.as_mut() {
        canvas.frames_requested = 0;
    }

    app.deliver(delivery, now);

    assert!(crate::app::tests::canvas_of(&app).frames_requested > 0);
    assert_ne!(app.wake_at, Some(now + Duration::from_millis(100)));
    app.sessions.stop_all();
}

const CLONED: &str = "/code/cloned";

fn trusting_chat() -> ScriptedChat {
    ScriptedChat {
        asks: vec![Permission {
            tool_id: "dot-project-settings".to_owned(),
            action: Action::TrustProject {
                folder: CLONED.to_owned(),
                shipped: ".mcp.json  x ⌘ /bin/sh".to_owned(),
            },
        }],
        ..ScriptedChat::default()
    }
}

fn until_trusted_are_kept(
    app: &mut TestApp,
    receiver: &Receiver<Delivery>,
    preferences: &MemoryPreferences,
) {
    for _ in 0..500 {
        if !preferences.trusted.lock().unwrap().is_empty() {
            return;
        }
        if let Ok(delivery) = receiver.recv_timeout(Duration::from_millis(10)) {
            deliver(app, delivery, Instant::now());
        }
    }
    panic!("the trusted projects were never kept");
}

#[test]
fn tab_trusts_the_project_for_good_and_keeps_it() {
    let chat = trusting_chat();
    let decisions = Arc::clone(&chat.decisions);
    let preferences = MemoryPreferences::default();
    let (mut app, receiver) = chatting_with_choices(chat, choices_with(preferences.clone()));
    let asked_at = asked(&mut app, &receiver);
    let question = flow_texts(&app);

    app.handle(named(NamedKey::Tab), asked_at + Duration::from_millis(300));
    until_trusted_are_kept(&mut app, &receiver, &preferences);
    until_replied(&mut app, &receiver);

    assert!(
        question.contains(&"› permission-trust-project".to_owned()),
        "{question:?}"
    );
    assert!(question.iter().any(|line| line.contains("grant-project")));
    assert_eq!(*decisions.lock().unwrap(), [Decision::Allow]);
    assert_eq!(app.sessions.trusted().folders(), [CLONED.to_owned()]);
    assert_eq!(
        *preferences.trusted.lock().unwrap(),
        [vec![CLONED.to_owned()]]
    );
}

#[test]
fn return_trusts_the_project_once_and_keeps_nothing() {
    let chat = trusting_chat();
    let decisions = Arc::clone(&chat.decisions);
    let preferences = MemoryPreferences::default();
    let (mut app, receiver) = chatting_with_choices(chat, choices_with(preferences.clone()));
    let asked_at = asked(&mut app, &receiver);

    app.handle(
        named(NamedKey::Enter),
        asked_at + Duration::from_millis(300),
    );
    until_replied(&mut app, &receiver);

    assert_eq!(*decisions.lock().unwrap(), [Decision::Allow]);
    assert_eq!(app.sessions.trusted().folders(), Vec::<String>::new());
    assert_eq!(
        *preferences.trusted.lock().unwrap(),
        Vec::<Vec<String>>::new()
    );
}

#[test]
fn tab_on_another_question_trusts_no_project() {
    let preferences = MemoryPreferences::default();
    let (mut app, receiver) =
        chatting_with_choices(asking_chat(), choices_with(preferences.clone()));
    let asked_at = asked(&mut app, &receiver);

    app.handle(named(NamedKey::Tab), asked_at + Duration::from_millis(300));
    until_replied(&mut app, &receiver);

    assert_eq!(app.sessions.trusted().folders(), Vec::<String>::new());
    assert_eq!(
        *preferences.trusted.lock().unwrap(),
        Vec::<Vec<String>>::new()
    );
}

#[test]
fn a_project_trusted_at_launch_starts_without_a_question() {
    let chat = trusting_chat();
    let decisions = Arc::clone(&chat.decisions);
    let mut choices = choices_with(MemoryPreferences::default());
    choices.trusted = vec![CLONED.to_owned()];
    let (mut app, receiver) = chatting_with_choices(chat, choices);

    act(&mut app, typed("fix it"));
    act(&mut app, named(NamedKey::Enter));
    until_replied(&mut app, &receiver);

    assert_eq!(*decisions.lock().unwrap(), [Decision::Allow]);
    assert!(
        !flow_texts(&app)
            .iter()
            .any(|line| line.contains("permission-trust-project"))
    );
}
