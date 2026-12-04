use std::time::{Duration, Instant};

use super::*;

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

#[test]
fn a_single_word_sounds_at_once() {
    let mut ticks = WordTicks::default();
    let planned = ticks.plan(1, 1, Instant::now());
    assert_eq!(planned.delays, vec![Duration::ZERO]);
    assert_eq!(planned.abandoned.len(), 0);
}

#[test]
fn words_in_one_move_tick_thirty_milliseconds_apart() {
    let mut ticks = WordTicks::default();
    let planned = ticks.plan(3, 1, Instant::now());
    assert_eq!(planned.delays, vec![ms(0), ms(30), ms(60)]);
}

#[test]
fn the_next_move_waits_for_the_last_tick() {
    let start = Instant::now();
    let mut ticks = WordTicks::default();
    ticks.plan(2, 1, start);
    let planned = ticks.plan(1, 2, start + ms(10));
    assert_eq!(planned.delays, vec![ms(50)]);
}

#[test]
fn a_long_stride_closes_up_to_twenty_five_milliseconds_and_plays_seven_at_most() {
    let mut ticks = WordTicks::default();
    let planned = ticks.plan(40, 1, Instant::now());
    assert_eq!(planned.delays.len(), 7);
    assert!(
        planned
            .delays
            .windows(2)
            .all(|pair| pair[1].checked_sub(pair[0]) == Some(ms(25)))
    );
}

#[test]
fn no_tick_runs_more_than_160_milliseconds_behind() {
    let start = Instant::now();
    let mut ticks = WordTicks::default();
    for step in 0..50 {
        let now = start + ms(step * 5);
        let planned = ticks.plan(3, step, now);
        for delay in planned.delays {
            assert!(delay <= MAX_WORD_LAG, "{delay:?} at step {step}");
        }
    }
}

#[test]
fn a_full_queue_gives_up_its_backlog_not_yet_heard() {
    let start = Instant::now();
    let mut ticks = WordTicks::default();
    ticks.plan(7, 1, start);
    let planned = ticks.plan(2, 2, start + ms(10));
    assert_eq!(planned.abandoned, vec![1]);
    assert_eq!(planned.delays[0], ms(15));
}

#[test]
fn ticks_never_fuse_with_the_last_one_heard() {
    let start = Instant::now();
    let mut ticks = WordTicks::default();
    ticks.plan(7, 1, start);
    let now = start + ms(31);
    let planned = ticks.plan(1, 2, now);
    let heard = start + ms(25);
    assert!(now + planned.delays[0] >= heard + MIN_WORD_GAP);
}

#[test]
fn a_queue_with_room_abandons_nothing() {
    let start = Instant::now();
    let mut ticks = WordTicks::default();
    ticks.plan(3, 1, start);
    assert_eq!(ticks.plan(1, 2, start + ms(20)).abandoned.len(), 0);
}

#[test]
fn no_word_plans_no_tick() {
    let mut ticks = WordTicks::default();
    assert_eq!(ticks.plan(0, 1, Instant::now()).delays.len(), 0);
}

#[test]
fn boxes_cascade_forty_five_milliseconds_apart() {
    let start = Instant::now();
    let mut cascade = Cascade::default();
    assert_eq!(cascade.next(start), Duration::ZERO);
    assert_eq!(cascade.next(start), ms(45));
    assert_eq!(cascade.next(start + ms(10)), ms(80));
    assert_eq!(cascade.next(start + ms(500)), Duration::ZERO);
}
