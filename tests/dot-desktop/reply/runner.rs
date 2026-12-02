use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::time::Duration;

use dot_api::{
    Archive, Cost, Detail, Ending, Failure, Happened, KeptId, Opening, PermissionMode, Text,
    ToolEnd,
};

use super::*;
use crate::keeping::tests::{MemoryArchive, MemoryJournal};
use crate::reply::Loaded;
use crate::reply::RecordingWakefulness;
use crate::reply::loaded::LOADED;
use crate::reply::recorder::Clock;
use crate::reply::tests::{ScriptedChat, Settling, asked, connected, unkept, wait_until};
use crate::sign_in::FakeConnector;
use crate::skills::Change;
use crate::status_bar::FixedSession;

const PATIENCE: Duration = Duration::from_secs(5);

fn started(chat: ScriptedChat) -> (Runner, Arc<FixedSession>, Receiver<ReplyNews>) {
    started_keeping(chat, unkept())
}

fn started_keeping(
    chat: ScriptedChat,
    recorder: Recorder<MemoryJournal>,
) -> (Runner, Arc<FixedSession>, Receiver<ReplyNews>) {
    let wakefulness = RecordingWakefulness::default();
    started_with(chat, recorder, &wakefulness)
}

fn started_watched(chat: ScriptedChat) -> (Runner, RecordingWakefulness, Receiver<ReplyNews>) {
    let wakefulness = RecordingWakefulness::default();
    let (runner, _session, received) = started_with(chat, unkept(), &wakefulness);
    (runner, wakefulness, received)
}

fn started_with(
    chat: ScriptedChat,
    recorder: Recorder<MemoryJournal>,
    wakefulness: &RecordingWakefulness,
) -> (Runner, Arc<FixedSession>, Receiver<ReplyNews>) {
    let (mailbox, received) = mpsc::channel();
    let session = Arc::new(FixedSession::default());
    let crew: Crew<FakeConnector, FixedSession, Sender<ReplyNews>, RecordingWakefulness> = Crew {
        connector: Arc::new(connected()),
        session: Arc::clone(&session),
        wakefulness: Arc::new(wakefulness.clone()),
        asking: Asking::new(PermissionMode::Bypass),
        mailbox,
    };
    (Runner::start((chat, recorder), crew), session, received)
}

fn reply(id: u64, cancellation: &Cancellation) -> Job {
    Job::Reply {
        id,
        prompt: asked("Salut"),
        opened: Opened::default(),
        cancellation: cancellation.clone(),
        settling: Cancellation::new(),
    }
}

fn end_of(received: &Receiver<ReplyNews>, id: u64) -> News {
    loop {
        let news = received.recv_timeout(PATIENCE).unwrap();
        if news.id == id && matches!(news.news, News::Ended(_)) {
            return news.news;
        }
    }
}

#[test]
fn a_reply_that_panics_ends_in_a_crash_and_starts_the_conversation_afresh() {
    let chat = ScriptedChat {
        panics: true,
        ..ScriptedChat::default()
    };
    let resets = Arc::clone(&chat.resets);
    let (runner, session, received) = started(chat);
    session.record(&Reply {
        context_tokens: 9_000,
        ..Reply::default()
    });

    runner.send(reply(0, &Cancellation::new()));

    assert_eq!(
        end_of(&received, 0),
        News::Ended(Err(Problem {
            text: Text::ReplyCrashed,
            cause: Some("the scripted chat fails".to_owned()),
        }))
    );
    assert_eq!(resets.load(Ordering::Relaxed), 1);
    assert_eq!(session.spending().usage.context_tokens, 0);
}

#[test]
fn keeps_answering_after_a_crash() {
    let chat = ScriptedChat {
        panics: true,
        ..ScriptedChat::default()
    };
    let (runner, _session, received) = started(chat);

    runner.send(reply(0, &Cancellation::new()));
    runner.send(reply(1, &Cancellation::new()));

    assert!(matches!(end_of(&received, 0), News::Ended(Err(_))));
    assert!(matches!(end_of(&received, 1), News::Ended(Err(_))));
}

#[test]
fn records_what_a_stopped_reply_spent_and_still_says_it_ended() {
    let chat = ScriptedChat {
        waits_to_be_stopped: true,
        spent: Some(Reply {
            context_tokens: 4_000,
            cost: Cost::from_micro_dollars(70_000),
            ..Reply::default()
        }),
        ..ScriptedChat::default()
    };
    let prompts = Arc::clone(&chat.prompts);
    let (runner, session, received) = started(chat);
    let cancellation = Cancellation::new();

    runner.send(reply(0, &cancellation));
    let started_at = std::time::Instant::now();
    while prompts.lock().unwrap().is_empty() {
        assert!(started_at.elapsed() < PATIENCE, "the reply never started");
        std::thread::sleep(Duration::from_millis(1));
    }
    cancellation.cancel();

    assert!(matches!(end_of(&received, 0), News::Ended(Err(_))));
    let usage = session.spending().usage;
    assert_eq!(usage.cost, Cost::from_micro_dollars(70_000));
    assert_eq!(usage.context_tokens, 4_000);
}

#[test]
fn counts_the_lines_tools_changed_in_the_session() {
    let chat = ScriptedChat {
        pieces: vec![ReplyEvent::ToolEnded {
            id: "t1".to_owned(),
            end: ToolEnd::Done(Detail::Changes {
                added: 3,
                removed: 1,
            }),
        }],
        ..ScriptedChat::default()
    };
    let (runner, session, received) = started(chat);

    runner.send(reply(0, &Cancellation::new()));
    end_of(&received, 0);

    let usage = session.spending().usage;
    assert_eq!((usage.lines_added, usage.lines_removed), (3, 1));
}

#[test]
fn a_reply_stopped_before_its_turn_never_reaches_claude() {
    let chat = ScriptedChat::default();
    let prompts = Arc::clone(&chat.prompts);
    let (runner, _session, received) = started(chat);
    let cancellation = Cancellation::new();
    cancellation.cancel();

    runner.send(reply(0, &cancellation));

    assert_eq!(
        end_of(&received, 0),
        News::Ended(Err(Problem::plain(Text::ReplyStopped)))
    );
    assert!(prompts.lock().unwrap().is_empty());
}

#[test]
fn starting_over_forgets_the_conversation_and_empties_the_context() {
    let chat = ScriptedChat::default();
    let resets = Arc::clone(&chat.resets);
    let (runner, session, received) = started(chat);
    runner.send(reply(0, &Cancellation::new()));
    end_of(&received, 0);

    let cancelled = Cancellation::new();
    cancelled.cancel();

    runner.send(Job::Reset);
    runner.send(reply(1, &cancelled));
    end_of(&received, 1);

    assert_eq!(resets.load(Ordering::Relaxed), 1);
    assert_eq!(session.spending().usage.context_tokens, 0);
    assert_eq!(
        session.spending().usage.cost,
        Cost::from_micro_dollars(30_000)
    );
}

#[test]
fn a_stopped_runner_takes_no_more_jobs() {
    let chat = ScriptedChat::default();
    let prompts = Arc::clone(&chat.prompts);
    let (mut runner, _session, received) = started(chat);

    runner.stop();
    runner.send(reply(0, &Cancellation::new()));

    assert!(received.try_recv().is_err());
    assert!(prompts.lock().unwrap().is_empty());
}
#[test]
fn settles_the_conversation_after_a_reply_that_ended_well() {
    let chat = ScriptedChat::default();
    let settles = Arc::clone(&chat.settles);
    let (runner, _session, received) = started(chat);

    runner.send(reply(0, &Cancellation::new()));

    assert!(matches!(end_of(&received, 0), News::Ended(Ok(_))));
    wait_until("nothing was settled", || {
        settles.load(Ordering::Relaxed) == 1
    });
    runner.send(reply(1, &Cancellation::new()));
    assert!(matches!(end_of(&received, 1), News::Ended(Ok(_))));
    wait_until("the second reply was not settled", || {
        settles.load(Ordering::Relaxed) == 2
    });
}

#[test]
fn settles_nothing_after_a_reply_that_failed() {
    let chat = ScriptedChat {
        failure: Some(dot_api::ReplyFailure::Overloaded),
        ..ScriptedChat::default()
    };
    let (settles, ended) = (Arc::clone(&chat.settles), Arc::clone(&chat.ended));
    let (mut runner, _session, received) = started(chat);

    runner.send(reply(0, &Cancellation::new()));
    assert!(matches!(end_of(&received, 0), News::Ended(Err(_))));
    runner.stop();

    assert!(ended.load(Ordering::Relaxed));
    assert_eq!(settles.load(Ordering::Relaxed), 0);
}

#[test]
fn keeps_answering_after_a_crash_between_two_prompts() {
    let chat = ScriptedChat {
        settling: Settling::Crashing,
        ..ScriptedChat::default()
    };
    let settles = Arc::clone(&chat.settles);
    let (runner, _session, received) = started(chat);

    runner.send(reply(0, &Cancellation::new()));
    runner.send(reply(1, &Cancellation::new()));

    assert!(matches!(end_of(&received, 0), News::Ended(Ok(_))));
    assert!(matches!(end_of(&received, 1), News::Ended(Ok(_))));
    wait_until("the second reply was not settled", || {
        settles.load(Ordering::Relaxed) == 2
    });
}

#[test]
fn hands_the_settling_its_own_way_to_be_stopped() {
    let chat = ScriptedChat {
        settling: Settling::UntilReleased,
        ..ScriptedChat::default()
    };
    let (settles, stopped) = (Arc::clone(&chat.settles), Arc::clone(&chat.settle_stopped));
    let (mut runner, _session, received) = started(chat);
    let (replying, settling) = (Cancellation::new(), Cancellation::new());

    runner.send(Job::Reply {
        id: 0,
        prompt: asked("Salut"),
        opened: Opened::default(),
        cancellation: replying.clone(),
        settling: settling.clone(),
    });
    assert!(matches!(end_of(&received, 0), News::Ended(Ok(_))));
    wait_until("nothing was settled", || {
        settles.load(Ordering::Relaxed) == 1
    });
    replying.cancel();
    std::thread::sleep(Duration::from_millis(20));
    let stopped_by_the_reply = stopped.load(Ordering::Relaxed);
    settling.cancel();
    runner.stop();

    assert!(!stopped_by_the_reply);
    assert!(stopped.load(Ordering::Relaxed));
}

#[test]
fn keeps_the_computer_awake_while_a_reply_works_then_lets_it_sleep() {
    let chat = ScriptedChat {
        waits_to_be_stopped: true,
        ..ScriptedChat::default()
    };
    let prompts = Arc::clone(&chat.prompts);
    let (runner, wakefulness, received) = started_watched(chat);
    let cancellation = Cancellation::new();

    runner.send(reply(0, &cancellation));
    wait_until("the reply never started", || {
        !prompts.lock().unwrap().is_empty()
    });
    let held_while_replying = wakefulness.held();
    cancellation.cancel();
    end_of(&received, 0);

    assert_eq!(held_while_replying, 1);
    wait_until("the computer was still held awake", || {
        wakefulness.held() == 0
    });
    assert_eq!(wakefulness.taken(), 1);
}

#[test]
fn keeps_the_computer_awake_while_the_conversation_settles() {
    let chat = ScriptedChat {
        settling: Settling::UntilReleased,
        ..ScriptedChat::default()
    };
    let (settles, released) = (Arc::clone(&chat.settles), Arc::clone(&chat.released));
    let (runner, wakefulness, received) = started_watched(chat);

    runner.send(reply(0, &Cancellation::new()));
    assert!(matches!(end_of(&received, 0), News::Ended(Ok(_))));
    wait_until("nothing was settled", || {
        settles.load(Ordering::Relaxed) == 1
    });
    let held_while_settling = wakefulness.held();
    released.store(true, Ordering::Relaxed);

    assert_eq!(held_while_settling, 1);
    wait_until("the computer was still held awake", || {
        wakefulness.held() == 0
    });
}

#[test]
fn starting_over_or_tuning_keeps_nothing_awake() {
    let chat = ScriptedChat::default();
    let (resets, tunings) = (Arc::clone(&chat.resets), Arc::clone(&chat.tunings));
    let (runner, wakefulness, _received) = started_watched(chat);

    runner.send(Job::Reset);
    runner.send(Job::Tune(crate::settings::tests::test_settings().tuning));
    wait_until("the conversation was not started over", || {
        resets.load(Ordering::Relaxed) == 1
    });
    wait_until("the conversation was not tuned", || {
        !tunings.lock().unwrap().is_empty()
    });

    assert_eq!(wakefulness.taken(), 0);
}

fn kept_by(archive: &MemoryArchive) -> Vec<Happened<'static>> {
    archive
        .shelved()
        .journals
        .get(&KeptId::new(1))
        .map_or_else(Vec::new, |records| {
            records
                .iter()
                .map(|record| record.happened.clone())
                .collect()
        })
}

fn keeping_in(archive: &MemoryArchive) -> Recorder<MemoryJournal> {
    Recorder::new(archive.journal(KeptId::new(1)), Clock::default())
}

#[test]
fn keeps_each_reply_then_what_the_chat_remembers() {
    let archive = MemoryArchive::default();
    let spent = Reply {
        cost: Cost::from_micro_dollars(42),
        ..Reply::default()
    };
    let chat = ScriptedChat {
        pieces: vec![ReplyEvent::Text("Bonjour".to_owned())],
        remembers: b"remembered".to_vec(),
        spent: Some(spent),
        ..ScriptedChat::default()
    };
    let (runner, _session, received) = started_keeping(chat, keeping_in(&archive));

    runner.send(reply(0, &Cancellation::new()));
    end_of(&received, 0);
    wait_until("the memory is kept", || {
        archive.shelved().memories.contains_key(&KeptId::new(1))
    });

    assert_eq!(
        kept_by(&archive),
        [
            Happened::Asked(dot_api::Asked {
                text: std::borrow::Cow::Owned("Salut".to_owned()),
                opening: Opening::Prompt,
                images: Vec::new(),
            }),
            Happened::Heard(std::borrow::Cow::Owned(ReplyEvent::Text(
                "Bonjour".to_owned()
            ))),
            Happened::Ended(Ending {
                spent,
                failure: None,
            }),
        ]
    );
    assert_eq!(
        archive.shelved().memories[&KeptId::new(1)],
        b"remembered".to_vec()
    );
}

#[test]
fn keeps_a_reply_stopped_before_its_turn_as_asked_then_stopped() {
    let archive = MemoryArchive::default();
    let (runner, _session, received) =
        started_keeping(ScriptedChat::default(), keeping_in(&archive));
    let cancellation = Cancellation::new();
    cancellation.cancel();

    runner.send(reply(0, &cancellation));
    wait_until("the reply is kept", || kept_by(&archive).len() == 2);
    drop(received);

    assert!(matches!(
        &kept_by(&archive)[1],
        Happened::Ended(Ending {
            failure: Some(Failure {
                text: Text::ReplyStopped,
                ..
            }),
            ..
        })
    ));
}

#[test]
fn keeps_a_fresh_start_and_the_forgotten_memory() {
    let archive = MemoryArchive::default();
    let chat = ScriptedChat {
        remembers: b"empty".to_vec(),
        ..ScriptedChat::default()
    };
    let (runner, _session, _received) = started_keeping(chat, keeping_in(&archive));

    runner.send(Job::Reset);
    wait_until("the memory is kept", || {
        archive.shelved().memories.contains_key(&KeptId::new(1))
    });

    assert_eq!(kept_by(&archive), [Happened::StartedOver]);
}

fn loaded_news(received: &Receiver<ReplyNews>) -> Loaded {
    loop {
        let news = received.recv_timeout(PATIENCE).unwrap();
        if let News::Loaded(loaded) = news.news {
            return loaded;
        }
    }
}

fn change(name: &str, loaded: bool, sequence: u64) -> Job {
    Job::Load(Change {
        name: name.to_owned(),
        loaded,
        sequence,
    })
}

fn names_of(loaded: &Loaded) -> Vec<&str> {
    loaded
        .skills
        .iter()
        .map(|skill| skill.name.as_str())
        .collect()
}

#[test]
fn loads_a_skill_for_claude_and_says_which_skills_are_loaded() {
    let chat = ScriptedChat::default();
    let loaded = Arc::clone(&chat.loaded);
    let (runner, _session, received) = started(chat);

    runner.send(change("simplify", true, 1));
    let first = loaded_news(&received);
    runner.send(change("rust-router", true, 2));
    runner.send(change("simplify", false, 3));
    let second = loaded_news(&received);
    let third = loaded_news(&received);

    assert_eq!((first.through, names_of(&first)), (1, vec!["simplify"]));
    assert_eq!(second.through, 2);
    assert_eq!((third.through, names_of(&third)), (3, vec!["rust-router"]));
    assert_eq!(*loaded.lock().unwrap(), ["rust-router"]);
}

#[test]
fn says_which_skills_are_loaded_when_asked() {
    let chat = ScriptedChat {
        in_context: vec!["held".to_owned()],
        ..ScriptedChat::default()
    };
    let (runner, _session, received) = started(chat);

    runner.send(Job::Report);
    runner.send(Job::Report);

    assert_eq!(names_of(&loaded_news(&received)), ["held"]);
    assert_eq!(names_of(&loaded_news(&received)), ["held"]);
}

#[test]
fn after_a_reply_says_only_what_changed() {
    let chat = ScriptedChat {
        in_context: vec!["held".to_owned()],
        ..ScriptedChat::default()
    };
    let (runner, _session, received) = started(chat);
    let cancellation = Cancellation::new();

    runner.send(reply(1, &cancellation));
    runner.send(reply(2, &cancellation));
    runner.send(change("simplify", true, 1));

    let mut lists = Vec::new();
    loop {
        let news = received.recv_timeout(PATIENCE).unwrap();
        if let News::Loaded(loaded) = news.news {
            assert_eq!(news.id, LOADED);
            let done = loaded.through == 1;
            lists.push(names_of(&loaded).join(" "));
            if done {
                break;
            }
        }
    }
    assert_eq!(lists, ["held", "held simplify"]);
}
