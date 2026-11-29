use std::path::PathBuf;

use super::*;
use crate::neighbours::registry::Registry;

const PROJECT: &str = "/projects/dot";

fn project() -> PathBuf {
    PathBuf::from(PROJECT)
}

struct Window {
    registry: Registry,
    me: u64,
    now: Instant,
}

impl Window {
    fn new() -> Self {
        let mut registry = Registry::default();
        let me = registry.join();
        registry.name(me, "Dot");
        Self {
            registry,
            me,
            now: Instant::now(),
        }
    }

    fn other(&mut self, name: &str, folder: Option<&str>, prompt: &str) -> u64 {
        let other = self.registry.join();
        self.registry.name(other, name);
        let folder = folder.map(PathBuf::from);
        self.registry
            .begin(other, (folder.as_deref(), prompt), self.now);
        other
    }

    fn at_work(&mut self) -> Vec<AtWork> {
        let folder = project();
        self.registry
            .begin(self.me, (Some(&folder), "go on"), self.now)
            .map_or_else(Vec::new, |briefing| briefing.at_work)
    }
}

#[test]
fn tells_who_answers_in_the_same_folder_what_it_was_asked_and_what_it_changed() {
    let mut window = Window::new();
    let other = window.other(
        "Session 2",
        Some(PROJECT),
        "rework the chat API\nthen test it",
    );
    let changed = project().join("crates/dot-model/src/chat.rs");
    window.registry.wrote(other, &changed, window.now);

    let at_work = window.at_work();

    assert_eq!(
        at_work,
        [AtWork {
            name: Some("Session 2".to_owned()),
            answering: true,
            asked: Some("rework the chat API".to_owned()),
            changed: vec!["crates/dot-model/src/chat.rs".to_owned()],
            more: 0,
        }]
    );
}

#[test]
fn leaves_out_a_session_in_an_unrelated_folder_or_without_one() {
    let mut window = Window::new();
    window.other("Elsewhere", Some("/projects/other"), "anything");
    window.other("Nowhere", None, "anything");

    assert_eq!(window.at_work(), []);
}

#[test]
fn tells_nothing_to_a_session_without_a_folder() {
    let mut window = Window::new();
    window.other("Session 2", Some(PROJECT), "anything");

    let briefing = window.registry.begin(window.me, (None, "hi"), window.now);

    assert_eq!(briefing, None);
}

#[test]
fn a_session_in_the_parent_folder_shares_only_the_files_inside_mine() {
    let mut window = Window::new();
    let other = window.other("Parent", Some("/projects"), "tidy up");
    window
        .registry
        .wrote(other, &project().join("README.md"), window.now);
    window.registry.wrote(
        other,
        &PathBuf::from("/projects/other/notes.md"),
        window.now,
    );

    let at_work = window.at_work();

    assert_eq!(at_work.len(), 1);
    assert_eq!(at_work[0].changed, ["README.md"]);
}

#[test]
fn a_session_that_went_quiet_ten_minutes_ago_is_no_longer_at_work() {
    let mut window = Window::new();
    let other = window.other("Session 2", Some(PROJECT), "anything");
    window.registry.end(other, window.now);

    window.now += ACTIVE_FOR;
    let still = window.at_work();
    window.registry.reset(window.me);
    window.now += Duration::from_secs(1);
    let gone = window.at_work();

    assert_eq!(still.len(), 1);
    assert!(!still[0].answering);
    assert_eq!(gone, []);
}

#[test]
fn a_recent_change_keeps_a_quiet_session_at_work() {
    let mut window = Window::new();
    let other = window.registry.join();
    window.registry.name(other, "Session 2");
    let folder = project();
    window
        .registry
        .begin(other, (Some(&folder), "x"), window.now);
    window.registry.end(other, window.now);
    window.now += ACTIVE_FOR + Duration::from_secs(1);
    window
        .registry
        .wrote(other, &folder.join("late.rs"), window.now);

    let at_work = window.at_work();

    assert_eq!(at_work.len(), 1);
    assert_eq!(at_work[0].changed, ["late.rs"]);
}

#[test]
fn lists_five_files_at_most_and_counts_the_others() {
    let mut window = Window::new();
    let other = window.other("Session 2", Some(PROJECT), "anything");
    for number in 0..8 {
        window
            .registry
            .wrote(other, &project().join(format!("{number}.rs")), window.now);
    }

    let at_work = window.at_work();

    assert_eq!(at_work[0].changed, ["7.rs", "6.rs", "5.rs", "4.rs", "3.rs"]);
    assert_eq!(at_work[0].more, 3);
}

#[test]
fn tells_of_three_sessions_at_most_in_the_order_they_opened() {
    let mut window = Window::new();
    for number in 2..=5 {
        window.other(&format!("Session {number}"), Some(PROJECT), "anything");
    }

    let names: Vec<Option<String>> = window.at_work().into_iter().map(|at| at.name).collect();

    assert_eq!(
        names,
        [
            Some("Session 2".to_owned()),
            Some("Session 3".to_owned()),
            Some("Session 4".to_owned())
        ]
    );
}

#[test]
fn a_session_that_closed_is_no_longer_at_work() {
    let mut window = Window::new();
    let other = window.other("Session 2", Some(PROJECT), "anything");

    window.registry.leave(other);

    assert_eq!(window.at_work(), []);
}

#[test]
fn reads_the_first_line_that_says_something() {
    assert_eq!(
        asked_of("\n   \n  fix the build \nand more"),
        Some("fix the build".to_owned())
    );
    assert_eq!(asked_of("a\tb\u{7}c"), Some("a b c".to_owned()));
    assert_eq!(asked_of(""), None);
    assert_eq!(asked_of(" \n\t\n"), None);
}

#[test]
fn cuts_a_long_first_line_at_eighty_characters() {
    let exact = "é".repeat(LONGEST_ASKED);
    let longer = "é".repeat(LONGEST_ASKED + 1);

    assert_eq!(asked_of(&exact), Some(exact.clone()));
    let cut = asked_of(&longer).unwrap();
    assert_eq!(cut.chars().count(), LONGEST_ASKED);
    assert!(cut.ends_with(CUT));
}

#[test]
fn folders_overlap_when_one_holds_the_other() {
    let dot = Path::new("/projects/dot");

    assert!(overlap(dot, dot));
    assert!(overlap(dot, Path::new("/projects")));
    assert!(overlap(Path::new("/projects"), dot));
    assert!(!overlap(dot, Path::new("/projects/dotfiles")));
}
