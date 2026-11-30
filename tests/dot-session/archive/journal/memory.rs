use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::*;
use crate::git::tests::ScratchFolder;

const STATE: &[u8] = br#"{"format":1}"#;
const FIRST: &[u8] = br#"{"role":"user","content":"a"}"#;
const BOTH: &[u8] = br#"{"role":"user","content":"a"},{"role":"assistant","content":"b"}"#;

fn memory(history: &[u8], round: u64) -> Memory<'_> {
    Memory {
        state: STATE.to_vec(),
        history,
        round,
    }
}

fn files_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn recalled(history: &[u8]) -> Recalled {
    Recalled {
        state: STATE.to_vec(),
        history: history.to_vec(),
    }
}

#[test]
fn keeps_a_memory_and_recalls_it() {
    let folder = ScratchFolder::new("memory-kept");

    keep(folder.path(), &memory(BOTH, 1), None).unwrap();

    assert_eq!(recall(folder.path()), Some(recalled(BOTH)));
    assert_eq!(files_in(folder.path()), ["history-1", MEMORY]);
}

#[test]
fn a_memory_without_history_needs_no_history_file() {
    let folder = ScratchFolder::new("memory-stateful");

    keep(folder.path(), &memory(b"", 1), None).unwrap();

    assert_eq!(recall(folder.path()), Some(recalled(b"")));
    assert_eq!(files_in(folder.path()), [MEMORY]);
}

#[test]
fn adds_only_what_the_history_gained_within_a_round() {
    let folder = ScratchFolder::new("memory-added");
    let before = keep(folder.path(), &memory(FIRST, 7), None).unwrap();
    let history = folder.path().join("history-1");
    let mut marked = fs::read(&history).unwrap();
    marked[0] = b'X';
    fs::write(&history, &marked).unwrap();

    let after = keep(folder.path(), &memory(BOTH, 7), Some(before)).unwrap();

    let kept = recall(folder.path()).unwrap().history;
    assert_eq!(kept[0], b'X');
    assert_eq!(kept[1..], BOTH[1..]);
    assert_eq!(after.history, 1);
    assert_eq!(files_in(folder.path()), ["history-1", MEMORY]);
}

#[test]
fn keeps_a_new_state_when_the_history_did_not_change() {
    let folder = ScratchFolder::new("memory-state");
    let before = keep(folder.path(), &memory(FIRST, 7), None).unwrap();
    let changed = Memory {
        state: b"other".to_vec(),
        ..memory(FIRST, 7)
    };

    keep(folder.path(), &changed, Some(before)).unwrap();

    assert_eq!(
        recall(folder.path()),
        Some(Recalled {
            state: b"other".to_vec(),
            history: FIRST.to_vec(),
        })
    );
}

#[test]
fn writes_a_new_history_when_the_round_changes_or_the_history_shrank() {
    for (round, history) in [(8, BOTH), (7, &FIRST[..10])] {
        let folder = ScratchFolder::new("memory-again");
        let before = keep(folder.path(), &memory(BOTH, 7), None).unwrap();
        let mut marked = fs::read(folder.path().join("history-1")).unwrap();
        marked[0] = b'X';
        fs::write(folder.path().join("history-1"), &marked).unwrap();

        let after = keep(folder.path(), &memory(history, round), Some(before)).unwrap();

        assert_eq!(recall(folder.path()), Some(recalled(history)), "{round}");
        assert_eq!(after.history, 2);
        assert_eq!(files_in(folder.path()), ["history-2", MEMORY]);
    }
}

#[test]
fn writes_whole_the_first_memory_of_a_launch() {
    let folder = ScratchFolder::new("memory-launch");
    keep(folder.path(), &memory(FIRST, 7), None).unwrap();

    let written = keep(folder.path(), &memory(BOTH, 7), None).unwrap();

    assert_eq!(written.history, 2);
    assert_eq!(recall(folder.path()), Some(recalled(BOTH)));
    assert_eq!(files_in(folder.path()), ["history-2", MEMORY]);
}

#[test]
fn a_crash_while_adding_leaves_the_memory_before() {
    let folder = ScratchFolder::new("memory-torn");
    keep(folder.path(), &memory(FIRST, 7), None).unwrap();
    let history = folder.path().join("history-1");
    let mut torn = fs::read(&history).unwrap();
    torn.extend_from_slice(br#",{"role":"assi"#);
    fs::write(&history, torn).unwrap();

    assert_eq!(recall(folder.path()), Some(recalled(FIRST)));
}

#[test]
fn recalls_nothing_from_a_history_shorter_than_kept_or_gone() {
    let folder = ScratchFolder::new("memory-short");
    keep(folder.path(), &memory(BOTH, 7), None).unwrap();
    let history = folder.path().join("history-1");

    fs::write(&history, FIRST).unwrap();
    let short = recall(folder.path());
    fs::remove_file(&history).unwrap();
    let gone = recall(folder.path());

    assert_eq!(short, None);
    assert_eq!(gone, None);
}

#[test]
fn an_addition_that_fails_leaves_the_memory_before() {
    let folder = ScratchFolder::new("memory-failed");
    let before = keep(folder.path(), &memory(FIRST, 7), None).unwrap();
    fs::remove_file(folder.path().join("history-1")).unwrap();
    fs::create_dir(folder.path().join("history-1")).unwrap();

    let failed = keep(folder.path(), &memory(BOTH, 7), Some(before));

    assert!(failed.is_err());
    let pointer = fs::read(folder.path().join(MEMORY)).unwrap();
    assert!(pointer.starts_with(br#"{"memory":2,"history":1,"length":29}"#));
}

#[test]
fn reads_the_memory_written_whole_before() {
    let folder = ScratchFolder::new("memory-before");
    folder.write(
        MEMORY,
        r#"{"format":1}
{"role":"user","content":"a"},{"role":"assistant","content":"b"}"#,
    );

    assert_eq!(recall(folder.path()), Some(recalled(BOTH)));
}

#[test]
fn recalls_nothing_of_an_unknown_or_damaged_memory() {
    for kept in [
        "",
        "no line",
        r#"{"memory":3,"history":1,"length":0}
state"#,
    ] {
        let folder = ScratchFolder::new("memory-unknown");
        folder.write(MEMORY, kept);

        assert_eq!(recall(folder.path()), None, "{kept}");
    }
    assert_eq!(recall(ScratchFolder::new("memory-none").path()), None);
}

#[test]
fn recalls_nothing_larger_than_dot_reads() {
    let folder = ScratchFolder::new("memory-large");
    keep(folder.path(), &memory(BOTH, 7), None).unwrap();
    let length = length_of(BOTH);

    assert_eq!(recall_within(folder.path(), length), Some(recalled(BOTH)));
    assert_eq!(recall_within(folder.path(), length - 1), None);

    let before = ScratchFolder::new("memory-large-before");
    let whole = [STATE, b"\n", BOTH].concat();
    fs::write(before.path().join(MEMORY), &whole).unwrap();
    assert_eq!(
        recall_within(before.path(), length_of(&whole)),
        Some(recalled(BOTH))
    );
    assert_eq!(recall_within(before.path(), length_of(&whole) - 1), None);
}

#[test]
fn forgets_the_histories_left_behind() {
    let folder = ScratchFolder::new("memory-leftovers");
    for leftover in ["history-3", "history-4.new", "history-", "history-x"] {
        folder.write(leftover, "old");
    }

    let written = keep(folder.path(), &memory(FIRST, 1), None).unwrap();

    assert_eq!(written.history, 4);
    assert_eq!(files_in(folder.path()), ["history-4", MEMORY]);
}

#[test]
fn keeps_its_history_for_its_owner_only() {
    let folder = ScratchFolder::new("memory-private");

    keep(folder.path(), &memory(FIRST, 1), None).unwrap();

    let mode = fs::metadata(folder.path().join("history-1"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}
