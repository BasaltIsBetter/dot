use std::time::{Duration, Instant};

use proptest::prelude::*;

use super::*;

const TIME_TO_READ: Duration = Duration::from_secs(5);
const ALMOST_TIME_TO_READ: Duration = Duration::from_nanos(4_999_999_999);

fn after(start: Instant, milliseconds: u64) -> Instant {
    start + Duration::from_millis(milliseconds)
}

fn one_agent_at_work() -> Waiting {
    let mut waiting = Waiting::default();
    waiting.started("a930".to_owned(), "toolu_1".to_owned());
    waiting
}

#[test]
fn listens_on_while_claude_has_not_ended_its_turn() {
    let start = Instant::now();
    let mut waiting = Waiting::default();
    waiting.reported(start);

    assert!(waiting.keeps_listening(after(start, 3_600_000)));
}

#[test]
fn stops_at_the_end_of_a_turn_when_nothing_works_in_the_background() {
    let start = Instant::now();
    let mut waiting = Waiting::default();

    waiting.idle(start);

    assert!(!waiting.keeps_listening(start));
}

#[test]
fn listens_on_while_an_agent_works_however_long_it_takes() {
    let start = Instant::now();
    let mut waiting = one_agent_at_work();

    waiting.idle(start);

    assert!(waiting.keeps_listening(after(start, 3_600_000)));
}

#[test]
fn stops_once_claude_has_read_the_report_of_the_last_agent() {
    let start = Instant::now();
    let mut waiting = one_agent_at_work();
    waiting.idle(start);

    assert!(waiting.ended("a930"));
    waiting.reported(after(start, 10_000));
    let before_reading = waiting.keeps_listening(after(start, 10_000));
    waiting.requested();
    let while_reading = waiting.keeps_listening(after(start, 3_600_000));
    waiting.idle(after(start, 12_000));

    assert!(before_reading);
    assert!(while_reading);
    assert!(!waiting.keeps_listening(after(start, 12_000)));
}

#[test]
fn a_report_read_within_the_turn_leaves_nothing_to_wait_for() {
    let start = Instant::now();
    let mut waiting = one_agent_at_work();
    waiting.ended("a930");
    waiting.reported(start);

    waiting.requested();
    waiting.idle(after(start, 1_000));

    assert!(!waiting.keeps_listening(after(start, 1_000)));
}

#[test]
fn gives_claude_code_some_time_to_read_a_report_that_came_after_its_turn() {
    let start = Instant::now();
    let mut waiting = one_agent_at_work();
    waiting.idle(start);
    waiting.ended("a930");
    let reported = after(start, 60_000);

    waiting.reported(reported);

    assert!(waiting.keeps_listening(reported + ALMOST_TIME_TO_READ));
    assert!(!waiting.keeps_listening(reported + TIME_TO_READ));
}

#[test]
fn counts_the_time_to_read_from_the_end_of_the_turn_when_the_report_came_during_it() {
    let start = Instant::now();
    let mut waiting = one_agent_at_work();
    waiting.ended("a930");
    waiting.reported(start);
    let idle = after(start, 10_000);

    waiting.idle(idle);

    assert!(waiting.keeps_listening(idle + ALMOST_TIME_TO_READ));
    assert!(!waiting.keeps_listening(idle + TIME_TO_READ));
}

#[test]
fn an_agent_whose_call_ended_works_no_more() {
    let start = Instant::now();
    let mut waiting = one_agent_at_work();
    waiting.started("b6sg".to_owned(), "toolu_2".to_owned());
    waiting.idle(start);

    waiting.call_ended("toolu_1");
    let one_left = waiting.keeps_listening(start);
    waiting.call_ended("toolu_2");

    assert!(one_left);
    assert!(!waiting.keeps_listening(start));
    assert!(!waiting.ended("a930"));
}

#[test]
fn tells_whether_a_task_was_an_agent_at_work() {
    let mut waiting = one_agent_at_work();

    assert!(!waiting.ended("bk4w"));
    assert!(waiting.ended("a930"));
    assert!(!waiting.ended("a930"));
}

#[derive(Clone, Copy, Debug)]
enum Happened {
    Started(usize),
    Reported(usize),
    CallEnded(usize),
    Requested,
    Idle,
}

fn happening() -> impl Strategy<Value = (Happened, u64)> {
    let agent = 0..3_usize;
    let what = prop_oneof![
        agent.clone().prop_map(Happened::Started),
        agent.clone().prop_map(Happened::Reported),
        agent.prop_map(Happened::CallEnded),
        Just(Happened::Requested),
        Just(Happened::Idle),
    ];
    (what, 0..20_000_u64)
}

proptest! {
    #[test]
    fn listens_while_an_agent_works_and_stops_once_nothing_is_left_to_read(
        story in proptest::collection::vec(happening(), 0..40)
    ) {
        let start = Instant::now();
        let mut now = start;
        let mut waiting = Waiting::default();
        let mut working = [false; 3];
        let mut unread = false;
        let mut idle = false;

        for (happened, waited) in story {
            now += Duration::from_millis(waited);
            match happened {
                Happened::Started(agent) if !working[agent] => {
                    waiting.started(format!("task-{agent}"), format!("toolu_{agent}"));
                    working[agent] = true;
                }
                Happened::Reported(agent) => {
                    if waiting.ended(&format!("task-{agent}")) {
                        waiting.reported(now);
                        unread = true;
                    }
                    working[agent] = false;
                }
                Happened::CallEnded(agent) => {
                    waiting.call_ended(&format!("toolu_{agent}"));
                    working[agent] = false;
                }
                Happened::Requested => {
                    waiting.requested();
                    unread = false;
                    idle = false;
                }
                Happened::Idle => {
                    waiting.idle(now);
                    idle = true;
                }
                Happened::Started(_) => {}
            }

            if !idle || working.contains(&true) {
                prop_assert!(waiting.keeps_listening(now));
            }
            if idle && !working.contains(&true) && !unread {
                prop_assert!(!waiting.keeps_listening(now));
            }
            if idle && !working.contains(&true) {
                prop_assert!(!waiting.keeps_listening(now + TIME_TO_READ));
            }
        }
    }
}
