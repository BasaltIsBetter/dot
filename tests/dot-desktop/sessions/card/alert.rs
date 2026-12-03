use std::time::{Duration, Instant};

use dot_api::{Choice, Question, Questions};

use crate::app::tests::IdTranslator;
use crate::sessions::card::tests::send;
use crate::sessions::card::{CardLook, State};
use crate::sessions::tests::sessions;

fn questions() -> Questions {
    Questions {
        tool_id: "q1".to_owned(),
        asked: vec![Question {
            header: "Scope".to_owned(),
            text: "Which scope?".to_owned(),
            details: String::new(),
            choices: vec![Choice::default(), Choice::default()],
            several: false,
        }],
    }
}

fn after(start: Instant, milliseconds: u64) -> Instant {
    start + Duration::from_millis(milliseconds)
}

#[test]
fn nothing_waits_while_no_other_session_asks() {
    let now = Instant::now();
    let (mut sessions, _receiver) = sessions(2);
    sessions.switch_to(0, &IdTranslator);

    assert_eq!(sessions.first_waiting(), None);
    assert_eq!(sessions.window_mark(), None);
    assert_eq!(sessions.next_alert(now), None);
    assert_eq!(sessions.count(), "1/2");
}

#[test]
fn knows_which_other_session_waits_for_an_answer() {
    let now = Instant::now();
    let (mut sessions, _receiver) = sessions(2);
    sessions.switch_to(0, &IdTranslator);
    let asking = &mut sessions.opened[1].conversation;
    send(asking, "audit", now);
    asking.put_questions(&questions(), now, &IdTranslator);

    assert_eq!(sessions.waiting().collect::<Vec<_>>(), [(1, now)]);
    assert_eq!(sessions.first_waiting(), Some(1));
    assert_eq!(sessions.window_mark(), Some("?"));
    assert_eq!(sessions.next_alert(now), Some(after(now, 50)));
    assert_eq!(sessions.count(), "1/2 ?1");
}

#[test]
fn counts_the_sessions_that_wait() {
    let now = Instant::now();
    let (mut sessions, _receiver) = sessions(3);
    sessions.switch_to(0, &IdTranslator);
    for index in [1, 2] {
        let asking = &mut sessions.opened[index].conversation;
        send(asking, "audit", now);
        asking.put_questions(&questions(), now, &IdTranslator);
    }

    assert_eq!(sessions.waiting().count(), 2);
    assert_eq!(sessions.count(), "1/3 ?2");
}

#[test]
fn the_session_shown_never_waits_on_its_own_card() {
    let now = Instant::now();
    let (mut sessions, _receiver) = sessions(2);
    sessions.switch_to(0, &IdTranslator);
    let shown = &mut sessions.opened[0].conversation;
    send(shown, "audit", now);
    shown.put_questions(&questions(), now, &IdTranslator);

    assert_eq!(sessions.first_waiting(), None);
    let cards = sessions.cards(CardLook::default(), now, &IdTranslator);
    assert_eq!(cards[0].state, State::Writing);
}

#[test]
fn a_session_that_asks_shows_it_on_its_card() {
    let now = Instant::now();
    let (mut sessions, _receiver) = sessions(2);
    sessions.switch_to(0, &IdTranslator);
    let asking = &mut sessions.opened[1].conversation;
    send(asking, "audit", now);
    asking.put_questions(&questions(), now, &IdTranslator);

    let cards = sessions.cards(CardLook::default(), now, &IdTranslator);

    assert_eq!(cards[1].state, State::Asking(now));
}

#[test]
fn marks_the_window_with_a_diamond_while_a_reply_waits_to_be_read() {
    let now = Instant::now();
    let (mut sessions, _receiver) = sessions(2);
    sessions.switch_to(0, &IdTranslator);

    sessions.opened[1].unread = Some(now);

    assert_eq!(sessions.window_mark(), Some("◆"));
}
