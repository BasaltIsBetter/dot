use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use dot_api::{Answer, Choice, Question, Questions};

use super::*;
use crate::reply::RecordingWakefulness;
use crate::reply::awake::Vigil;

const PATIENCE: Duration = Duration::from_secs(5);
const PROMPT: Duration = Duration::from_millis(500);

fn questions() -> Questions {
    Questions {
        tool_id: "toolu_q".to_owned(),
        asked: vec![Question {
            header: "Scope".to_owned(),
            text: "Which scope?".to_owned(),
            details: String::new(),
            choices: vec![Choice::default(), Choice::default()],
            several: false,
        }],
    }
}

fn put_in_the_background(
    asking: &Asking,
    cancellation: &Cancellation,
    wakefulness: &RecordingWakefulness,
) -> (Receiver<Answers>, Receiver<ReplyNews>) {
    let (sender, receiver) = mpsc::channel();
    let (answer, answers) = mpsc::channel();
    let asking = asking.clone();
    let cancellation = cancellation.clone();
    let wakefulness = wakefulness.clone();
    thread::spawn(move || {
        let deliver = move |news: ReplyNews| sender.send(news).unwrap();
        let vigil = Vigil::keep(&wakefulness);
        let asker = Asker {
            id: 9,
            asking,
            deliver: &deliver,
            vigil: &vigil,
        };
        answer
            .send(asker.wait_for_answers(&questions(), &cancellation))
            .unwrap();
    });
    (answers, receiver)
}

#[test]
fn hands_the_questions_over_then_waits_for_the_answers_even_without_asking_first() {
    let asking = Asking::new(dot_api::PermissionMode::Bypass);
    let wakefulness = RecordingWakefulness::default();
    let (answers, news) = put_in_the_background(&asking, &Cancellation::new(), &wakefulness);

    let heard = news.recv_timeout(PATIENCE).unwrap();
    assert_eq!(heard.id, 9);
    assert_eq!(heard.news, News::Questioned(questions()));
    assert!(answers.recv_timeout(PROMPT).is_err());

    let given = Answers::Given(vec![Answer {
        picked: vec![1],
        own: String::new(),
    }]);
    assert!(asking.answer_questions(given.clone()));

    assert_eq!(answers.recv_timeout(PATIENCE), Ok(given));
    assert!(!asking.answer_questions(Answers::Closed));
}

#[test]
fn a_stopped_reply_closes_the_questions_at_once() {
    let asking = Asking::new(dot_api::PermissionMode::Ask);
    let cancellation = Cancellation::new();
    let wakefulness = RecordingWakefulness::default();
    let (answers, news) = put_in_the_background(&asking, &cancellation, &wakefulness);
    news.recv_timeout(PATIENCE).unwrap();

    let stopped = Instant::now();
    cancellation.cancel();

    assert_eq!(answers.recv_timeout(PATIENCE), Ok(Answers::Closed));
    assert!(stopped.elapsed() < PROMPT);
}

#[test]
fn puts_nothing_to_the_user_once_the_reply_stopped() {
    let asking = Asking::new(dot_api::PermissionMode::Ask);
    let cancellation = Cancellation::new();
    cancellation.cancel();
    let wakefulness = RecordingWakefulness::default();

    let (answers, news) = put_in_the_background(&asking, &cancellation, &wakefulness);

    assert_eq!(answers.recv_timeout(PATIENCE), Ok(Answers::Closed));
    assert!(news.recv_timeout(PROMPT).is_err());
}

#[test]
fn closes_the_questions_when_nobody_can_answer_any_more() {
    let asking = Asking::new(dot_api::PermissionMode::Ask);
    let wakefulness = RecordingWakefulness::default();
    let (answers, news) = put_in_the_background(&asking, &Cancellation::new(), &wakefulness);
    news.recv_timeout(PATIENCE).unwrap();

    asking.shared().questioned.take();

    assert_eq!(answers.recv_timeout(PATIENCE), Ok(Answers::Closed));
}
