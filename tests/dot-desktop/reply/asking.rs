use std::sync::mpsc::Receiver;
use std::thread;
use std::time::{Duration, Instant};

use dot_api::Action;

use super::*;
use crate::reply::RecordingWakefulness;

const PATIENCE: Duration = Duration::from_secs(5);
const PROMPT: Duration = Duration::from_millis(500);

fn run(command: &str) -> Permission {
    Permission {
        tool_id: "t1".to_owned(),
        action: Action::Run {
            command: command.to_owned(),
        },
    }
}

fn change(path: &str) -> Permission {
    Permission {
        tool_id: "t2".to_owned(),
        action: Action::Change {
            path: path.to_owned(),
        },
    }
}

fn ask_in_the_background(
    asking: &Asking,
    permission: Permission,
    cancellation: &Cancellation,
) -> (Receiver<Decision>, Receiver<ReplyNews>) {
    let wakefulness = RecordingWakefulness::default();
    ask_watched(asking, permission, cancellation, &wakefulness)
}

fn ask_watched(
    asking: &Asking,
    permission: Permission,
    cancellation: &Cancellation,
    wakefulness: &RecordingWakefulness,
) -> (Receiver<Decision>, Receiver<ReplyNews>) {
    let (sender, receiver) = mpsc::channel();
    let (decide, decision) = mpsc::channel();
    let asking = asking.clone();
    let cancellation = cancellation.clone();
    let wakefulness = wakefulness.clone();
    thread::spawn(move || {
        let deliver = move |news: ReplyNews| sender.send(news).unwrap();
        let vigil = Vigil::keep(&wakefulness);
        let asker = Asker {
            id: 7,
            asking,
            deliver: &deliver,
            vigil: &vigil,
        };
        decide.send(asker.ask(&permission, &cancellation)).unwrap();
    });
    (decision, receiver)
}

fn decided(asking: &Asking, permission: &Permission, answer: Answer) -> Decision {
    let (asked, news) = ask_in_the_background(asking, permission.clone(), &Cancellation::new());
    let heard = news.recv_timeout(PATIENCE).unwrap();
    assert_eq!(heard.id, 7);
    assert_eq!(heard.news, News::Asked(permission.clone()));
    assert!(asking.answer(answer, permission));
    asked.recv_timeout(PATIENCE).unwrap()
}

fn asks_again(asking: &Asking, permission: Permission) -> bool {
    let cancellation = Cancellation::new();
    let (asked, news) = ask_in_the_background(asking, permission, &cancellation);
    let asked_again = news.recv_timeout(PROMPT).is_ok();
    cancellation.cancel();
    asked.recv_timeout(PATIENCE).unwrap();
    asked_again
}

#[test]
fn hands_over_the_question_then_waits_for_the_user() {
    let asking = Asking::new(PermissionMode::Ask);

    assert_eq!(decided(&asking, &run("ls"), Answer::Allow), Decision::Allow);
    assert_eq!(decided(&asking, &run("ls"), Answer::Deny), Decision::Deny);
}

#[test]
fn yes_always_covers_what_the_action_grants_until_the_window_closes() {
    let asking = Asking::new(PermissionMode::Ask);

    assert_eq!(
        decided(&asking, &run("cargo test"), Answer::Always),
        Decision::Allow
    );
    assert_eq!(
        decided(&asking, &change("src/a.rs"), Answer::Always),
        Decision::Allow
    );

    assert!(!asks_again(&asking, run("cargo test")));
    assert!(!asks_again(&asking, change("src/b.rs")));
    assert!(asks_again(&asking, run("cargo test --release")));
}

#[test]
fn a_plain_yes_covers_nothing_more() {
    let asking = Asking::new(PermissionMode::Ask);

    decided(&asking, &run("ls"), Answer::Allow);

    assert!(asks_again(&asking, run("ls")));
}

#[test]
fn a_stopped_reply_refuses_at_once() {
    let asking = Asking::new(PermissionMode::Ask);
    let cancellation = Cancellation::new();
    let (asked, news) = ask_in_the_background(&asking, run("ls"), &cancellation);
    news.recv_timeout(PATIENCE).unwrap();

    let stopped = Instant::now();
    cancellation.cancel();

    assert_eq!(asked.recv_timeout(PATIENCE), Ok(Decision::Deny));
    assert!(stopped.elapsed() < PROMPT);
}

#[test]
fn refuses_when_nobody_can_answer_any_more() {
    let asking = Asking::new(PermissionMode::Ask);
    let (asked, news) = ask_in_the_background(&asking, run("ls"), &Cancellation::new());
    news.recv_timeout(PATIENCE).unwrap();

    asking.shared().waiting.take();

    assert_eq!(asked.recv_timeout(PATIENCE), Ok(Decision::Deny));
}

#[test]
fn an_answer_with_no_question_waiting_does_nothing() {
    let asking = Asking::new(PermissionMode::Ask);

    assert!(!asking.answer(Answer::Always, &run("ls")));
    assert_eq!(asking.shared().policy, Policy::new(PermissionMode::Ask));
}

#[test]
fn waits_as_long_as_the_user_takes_to_answer() {
    let asking = Asking::new(PermissionMode::Ask);
    let permission = run("ls");
    let (asked, news) = ask_in_the_background(&asking, permission.clone(), &Cancellation::new());
    news.recv_timeout(PATIENCE).unwrap();

    thread::sleep(Duration::from_millis(200));
    assert!(asking.answer(Answer::Allow, &permission));

    assert_eq!(asked.recv_timeout(PATIENCE), Ok(Decision::Allow));
}

fn bypassed(permission: &Permission, cancellation: &Cancellation) -> (Decision, usize) {
    let (decision, news) = ask_in_the_background(
        &Asking::new(PermissionMode::Bypass),
        permission.clone(),
        cancellation,
    );
    let decision = decision.recv_timeout(PATIENCE).unwrap();
    (decision, news.try_iter().count())
}

#[test]
fn bypass_allows_every_action_without_asking() {
    let cancellation = Cancellation::new();

    for permission in [run("rm -rf build"), change("/etc/hosts")] {
        let (decision, questions) = bypassed(&permission, &cancellation);

        assert_eq!(decision, Decision::Allow);
        assert_eq!(questions, 0);
    }
}

#[test]
fn bypass_still_refuses_a_stopped_reply() {
    let cancellation = Cancellation::new();
    cancellation.cancel();

    let (decision, questions) = bypassed(&run("ls"), &cancellation);

    assert_eq!(decision, Decision::Deny);
    assert_eq!(questions, 0);
}

#[test]
fn always_on_a_change_never_lets_a_git_hook_through() {
    let asking = Asking::new(PermissionMode::Ask);
    decided(&asking, &change("src/main.rs"), Answer::Always);

    assert!(!asks_again(&asking, change("README.md")));
    assert!(asks_again(&asking, change(".git/hooks/pre-commit")));
}

#[test]
fn lets_the_computer_sleep_while_the_question_waits_then_keeps_it_awake_again() {
    let asking = Asking::new(PermissionMode::Ask);
    let permission = run("ls");
    let wakefulness = RecordingWakefulness::default();
    let (asked, news) = ask_watched(
        &asking,
        permission.clone(),
        &Cancellation::new(),
        &wakefulness,
    );
    news.recv_timeout(PATIENCE).unwrap();
    let held_while_waiting = wakefulness.held();

    assert!(asking.answer(Answer::Allow, &permission));
    assert_eq!(asked.recv_timeout(PATIENCE), Ok(Decision::Allow));

    assert_eq!(held_while_waiting, 0);
    assert_eq!(wakefulness.taken(), 2);
}

#[test]
fn an_action_allowed_without_a_question_never_lets_the_computer_sleep() {
    let wakefulness = RecordingWakefulness::default();
    let (asked, _news) = ask_watched(
        &Asking::new(PermissionMode::Bypass),
        run("ls"),
        &Cancellation::new(),
        &wakefulness,
    );

    assert_eq!(asked.recv_timeout(PATIENCE), Ok(Decision::Allow));
    assert_eq!(wakefulness.taken(), 1);
}

#[test]
fn says_it_asks_first_only_while_actions_are_asked() {
    let asking = Asking::new(PermissionMode::Ask);
    let wakefulness = RecordingWakefulness::default();
    let vigil = Vigil::keep(&wakefulness);
    let deliver = |_: ReplyNews| {};
    let asker = Asker {
        id: 7,
        asking: asking.clone(),
        deliver: &deliver,
        vigil: &vigil,
    };

    let while_asking = asker.asks_first();
    asking.switch_to(PermissionMode::Bypass);

    assert!(while_asking);
    assert!(!asker.asks_first());
}

fn trust(folder: &str) -> Permission {
    Permission {
        tool_id: "dot-project-settings".to_owned(),
        action: Action::TrustProject {
            folder: folder.to_owned(),
            shipped: ".mcp.json  x ⌘ /bin/sh".to_owned(),
        },
    }
}

#[test]
fn asks_about_a_project_even_when_every_action_is_allowed() {
    let asking = Asking::new(PermissionMode::Bypass);

    assert_eq!(
        decided(&asking, &trust("/code/cloned"), Answer::Deny),
        Decision::Deny
    );
    assert!(asks_again(&asking, trust("/code/cloned")));
}

#[test]
fn starts_with_a_trusted_project_without_asking() {
    let trusted = Trusted::default();
    trusted.trust_all(vec!["/code/mine".to_owned()]);
    let asking = Asking::new(PermissionMode::Ask).trusting(trusted);

    assert!(!asks_again(&asking, trust("/code/mine")));
    assert!(asks_again(&asking, trust("/code/other")));
}

#[test]
fn yes_always_trusts_the_project_in_every_session_that_shares_the_list() {
    let trusted = Trusted::default();
    let first = Asking::new(PermissionMode::Bypass).trusting(trusted.clone());
    let second = Asking::new(PermissionMode::Bypass).trusting(trusted.clone());

    assert_eq!(
        decided(&first, &trust("/code/mine"), Answer::Always),
        Decision::Allow
    );

    assert_eq!(trusted.folders(), vec!["/code/mine".to_owned()]);
    assert!(!asks_again(&second, trust("/code/mine")));
}

#[test]
fn yes_once_trusts_the_project_for_that_launch_only() {
    let trusted = Trusted::default();
    let asking = Asking::new(PermissionMode::Bypass).trusting(trusted.clone());

    assert_eq!(
        decided(&asking, &trust("/code/mine"), Answer::Allow),
        Decision::Allow
    );

    assert_eq!(trusted.folders(), Vec::<String>::new());
    assert!(asks_again(&asking, trust("/code/mine")));
}

#[test]
fn a_trusted_project_does_not_let_other_actions_through() {
    let trusted = Trusted::default();
    trusted.trust_all(vec!["ls".to_owned()]);
    let asking = Asking::new(PermissionMode::Ask).trusting(trusted);

    assert!(asks_again(&asking, run("ls")));
}

#[test]
fn keeps_each_trusted_folder_once() {
    let trusted = Trusted::default();

    trusted.trust_all(vec!["/a".to_owned(), "/b".to_owned(), "/a".to_owned()]);

    assert_eq!(trusted.folders(), vec!["/a".to_owned(), "/b".to_owned()]);
}
