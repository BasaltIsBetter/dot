use std::sync::mpsc;

use super::*;
use crate::reply::tests::ScriptedChat;

#[test]
fn reports_what_changed_or_when_asked_with_the_last_change_applied() {
    let chat = ScriptedChat {
        in_context: vec!["held".to_owned()],
        ..ScriptedChat::default()
    };
    let (mailbox, received) = mpsc::channel();
    let mut reporter = Reporter::default();

    reporter.report(&chat, &mailbox, false);
    reporter.report(&chat, &mailbox, false);
    reporter.loaded_through(4);
    reporter.report(&chat, &mailbox, true);

    let news: Vec<ReplyNews> = received.try_iter().collect();
    assert_eq!(news.len(), 2);
    assert!(news.iter().all(|news| news.id == LOADED));
    assert_eq!(
        news[1].news,
        News::Loaded(Loaded {
            through: 4,
            skills: vec![LoadedSkill {
                name: "held".to_owned(),
                in_context: true,
            }],
        })
    );
}

#[test]
fn reports_nothing_while_nothing_is_loaded_unless_asked() {
    let chat = ScriptedChat::default();
    let (mailbox, received) = mpsc::channel::<ReplyNews>();
    let mut reporter = Reporter::default();

    reporter.report(&chat, &mailbox, false);
    assert_eq!(received.try_iter().count(), 0);
    reporter.report(&chat, &mailbox, true);
    assert_eq!(received.try_iter().count(), 1);
}
