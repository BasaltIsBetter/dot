use std::time::Duration;

use dot_api::AtWork;

use super::*;

const PROJECT: &str = "/projects/dot";

pub(crate) fn named(registry: &mut Registry, name: &str) -> u64 {
    let id = registry.join();
    registry.name(id, name);
    id
}

pub(crate) fn begin(registry: &mut Registry, id: u64, now: Instant) -> Option<Briefing> {
    let folder = PathBuf::from(PROJECT);
    registry.begin(id, (Some(&folder), "keep going"), now)
}

pub(crate) fn two_sessions() -> (Registry, u64, u64) {
    let mut registry = Registry::default();
    let first = named(&mut registry, "Dot");
    let second = named(&mut registry, "Session 2");
    (registry, first, second)
}

#[test]
fn a_session_that_closes_drops_what_waited_for_it() {
    let (mut registry, first, second) = two_sessions();
    registry.send(first, "Session 2", "hi").unwrap();

    registry.leave(second);

    assert_eq!(begin(&mut registry, second, Instant::now()), None);
}

#[test]
fn names_the_session_behind_a_clash_and_how_long_ago() {
    let (mut registry, first, second) = two_sessions();
    let file = PathBuf::from("/projects/dot/main.rs");
    let now = Instant::now();
    registry.wrote(first, &file, now);

    let clash = registry.clash(second, &file, now + Duration::from_secs(40));

    assert_eq!(
        clash,
        Some(Clash {
            by: Some("Dot".to_owned()),
            ago: Duration::from_secs(40),
        })
    );
    registry.read(second, &file);
    assert_eq!(registry.clash(second, &file, now), None);
}

#[test]
fn a_closed_session_s_changes_still_clash_under_its_last_name() {
    let (mut registry, first, second) = two_sessions();
    let file = PathBuf::from("/projects/dot/main.rs");
    let now = Instant::now();
    registry.wrote(first, &file, now);
    registry.name(first, "Renamed");

    registry.leave(first);

    let clash = registry.clash(second, &file, now).unwrap();
    assert_eq!(clash.by.as_deref(), Some("Renamed"));
}

#[test]
fn an_unnamed_session_clashes_without_a_name() {
    let mut registry = Registry::default();
    let first = registry.join();
    let second = registry.join();
    let file = PathBuf::from("/projects/dot/main.rs");
    let now = Instant::now();
    registry.wrote(first, &file, now);

    assert_eq!(registry.clash(second, &file, now).unwrap().by, None);
}

#[test]
fn tells_the_others_at_work_once_until_something_changes() {
    let (mut registry, first, second) = two_sessions();
    let now = Instant::now();
    begin(&mut registry, first, now);

    let told = begin(&mut registry, second, now).unwrap();
    let quiet = begin(&mut registry, second, now);
    registry.wrote(first, &PathBuf::from(PROJECT).join("a.rs"), now);
    let news = begin(&mut registry, second, now).unwrap();

    assert_eq!(told.at_work.len(), 1);
    assert_eq!(quiet, None);
    assert_eq!(news.at_work[0].changed, ["a.rs"]);
}

#[test]
fn starting_afresh_tells_everything_again() {
    let (mut registry, first, second) = two_sessions();
    let now = Instant::now();
    begin(&mut registry, first, now);
    begin(&mut registry, second, now);

    registry.reset(second);

    assert_eq!(begin(&mut registry, second, now).unwrap().at_work.len(), 1);
}

#[test]
fn only_new_messages_come_when_the_others_did_not_change() {
    let (mut registry, first, second) = two_sessions();
    let now = Instant::now();
    begin(&mut registry, first, now);
    begin(&mut registry, second, now);

    registry
        .send(first, "Session 2", "done with chat.rs")
        .unwrap();
    let briefing = begin(&mut registry, second, now).unwrap();

    assert_eq!(briefing.at_work, []);
    assert_eq!(briefing.messages.len(), 1);
}

#[test]
fn ending_a_reply_shows_the_session_as_no_longer_answering() {
    let (mut registry, first, second) = two_sessions();
    let now = Instant::now();
    begin(&mut registry, first, now);
    let answering = begin(&mut registry, second, now).unwrap().at_work;

    registry.end(first, now);
    registry.reset(second);
    let quiet = begin(&mut registry, second, now).unwrap().at_work;

    let expected = |answering| AtWork {
        name: Some("Dot".to_owned()),
        answering,
        asked: Some("keep going".to_owned()),
        changed: Vec::new(),
        more: 0,
    };
    assert_eq!(answering, [expected(true)]);
    assert_eq!(quiet, [expected(false)]);
}

#[test]
fn a_session_that_left_or_never_joined_does_nothing() {
    let mut registry = Registry::default();
    let gone = registry.join();
    registry.leave(gone);
    let now = Instant::now();

    registry.name(gone, "Ghost");
    registry.end(gone, now);
    registry.reset(gone);

    assert_eq!(begin(&mut registry, 99, now), None);
    assert_eq!(registry.send(99, "Ghost", "hi"), Err(SendError::Alone));
}
