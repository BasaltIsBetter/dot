use std::time::Duration;

use super::*;

const LINE: usize = 6;

fn lines(count: usize) -> Vec<Range<usize>> {
    (0..count)
        .map(|line| line * (LINE + 1)..line * (LINE + 1) + LINE)
        .collect()
}

fn view(count: usize, room: usize, now: Instant) -> SubjectView {
    let mut view = SubjectView::new(lines(count), now);
    view.fit_to(room);
    view
}

fn first_shown(view: &SubjectView) -> Option<usize> {
    view.shown().first().map(|row| row.start / (LINE + 1))
}

#[test]
fn shows_nothing_and_has_seen_nothing_before_it_is_fitted() {
    let view = SubjectView::new(lines(3), Instant::now());

    assert_eq!(view.shown(), &[]);
    assert_eq!((view.hidden_above(), view.hidden_below()), (0, 3));
    assert!(!view.is_seen_whole());
}

#[test]
fn an_empty_subject_is_seen_whole_at_once() {
    let now = Instant::now();

    assert!(SubjectView::new(std::iter::once(0..0).collect(), now).is_seen_whole());
    assert!(SubjectView::new(Vec::new(), now).is_seen_whole());
}

#[test]
fn shows_as_many_rows_as_there_is_room_for_and_counts_the_rest() {
    let fits = view(4, 10, Instant::now());
    let taller = view(25, 10, Instant::now());

    assert_eq!(fits.shown().len(), 4);
    assert_eq!(fits.hidden_below(), 0);
    assert!(fits.is_seen_whole());
    assert_eq!(taller.shown().len(), 10);
    assert_eq!((taller.hidden_above(), taller.hidden_below()), (0, 15));
    assert!(!taller.is_seen_whole());
}

#[test]
fn pages_down_by_its_room_and_stops_on_the_last_page() {
    let now = Instant::now();
    let mut view = view(25, 10, now);

    view.page_down(now);
    assert_eq!(first_shown(&view), Some(10));
    assert!(!view.is_seen_whole());
    view.page_down(now);
    assert_eq!(first_shown(&view), Some(15));
    assert_eq!((view.hidden_above(), view.hidden_below()), (15, 0));
    assert!(view.is_seen_whole());
}

#[test]
fn pages_up_to_the_top_and_remembers_what_was_seen() {
    let now = Instant::now();
    let mut view = view(25, 10, now);
    view.page_down(now);
    view.page_down(now);

    view.page_up(now);
    assert_eq!(first_shown(&view), Some(5));
    view.page_up(now);
    view.page_up(now);

    assert_eq!(first_shown(&view), Some(0));
    assert!(view.is_seen_whole());
}

#[test]
fn counts_the_time_from_the_last_move_only() {
    let now = Instant::now();
    let moved = now + Duration::from_millis(5);
    let mut view = view(25, 10, now);

    view.page_up(moved);
    assert_eq!(view.moved_at(), now);
    view.page_down(moved);
    assert_eq!(view.moved_at(), moved);
    view.page_down(moved + Duration::from_millis(5));
    view.page_down(moved + Duration::from_millis(9));
    assert_eq!(view.moved_at(), moved + Duration::from_millis(5));
}

#[test]
fn a_smaller_room_keeps_the_last_page_in_view_and_a_larger_one_sees_more() {
    let now = Instant::now();
    let mut view = view(25, 10, now);
    view.page_down(now);
    view.page_down(now);

    view.fit_to(20);
    assert_eq!(first_shown(&view), Some(5));
    view.fit_to(5);
    assert_eq!(first_shown(&view), Some(5));
    assert_eq!(view.shown().len(), 5);

    let mut growing = SubjectView::new(lines(25), now);
    growing.fit_to(10);
    growing.fit_to(25);
    assert!(growing.is_seen_whole());
}

#[test]
fn keeps_its_first_row_and_what_was_seen_when_the_rows_change() {
    let now = Instant::now();
    let mut view = view(25, 10, now);
    view.page_down(now);
    let first_byte = view.shown()[0].start;
    let halves: Vec<Range<usize>> = lines(25)
        .into_iter()
        .flat_map(|row| {
            [
                row.start..row.start + LINE / 2,
                row.start + LINE / 2..row.end,
            ]
        })
        .collect();

    view.rewrap(halves);

    assert_eq!(view.shown()[0].start, first_byte);
    assert_eq!(view.shown().len(), 10);
    assert!(!view.is_seen_whole());
    view.page_down(now);
    assert!(!view.is_seen_whole());
    view.page_down(now);
    assert!(view.is_seen_whole());
}

#[test]
fn rows_that_grow_past_what_was_seen_are_not_seen() {
    let now = Instant::now();
    let mut view = view(4, 2, now);
    view.page_down(now);
    assert!(view.is_seen_whole());

    view.rewrap(lines(6));

    assert!(!view.is_seen_whole());
}
