use std::fs;

use dot_api::{Hue, Journal, KeptSession};

use super::*;
use crate::archive::journal::tests::{asked, heard};
use crate::git::tests::ScratchFolder;

fn kept(id: u64, name: Option<&str>) -> KeptSession {
    KeptSession {
        id: KeptId::new(id),
        name: name.map(str::to_owned),
        hue: Hue::Cyan,
        folder: Some(PathBuf::from("/Users/me/Dot")),
        model: None,
        effort: None,
    }
}

fn sessions_in(folder: &ScratchFolder) -> PathBuf {
    folder.path().join("sessions")
}

#[test]
fn keeps_nothing_without_a_folder() {
    let archive = FileArchive::new(None);

    assert_eq!(archive.restore(&[]), Shelf::default());
    assert!(archive.arrange(&Arrangement::default()).is_err());
    assert!(
        archive
            .journal(KeptId::new(1))
            .write(&asked(0, "a"))
            .is_err()
    );
}

#[test]
fn restores_nothing_at_the_first_launch() {
    let folder = ScratchFolder::new("archive-first");

    assert_eq!(
        FileArchive::new(Some(sessions_in(&folder))).restore(&[]),
        Shelf::default()
    );
}

#[test]
fn restores_the_sessions_it_kept_in_order_with_their_conversations() {
    let folder = ScratchFolder::new("archive-kept");
    let archive = FileArchive::new(Some(sessions_in(&folder)));
    let mut journal = archive.journal(KeptId::new(2));
    journal.write(&asked(0, "Salut")).unwrap();
    journal.write(&heard(10, "Bonjour")).unwrap();
    journal
        .keep_memory(&dot_api::Memory {
            state: b"remembered".to_vec(),
            history: b"",
            round: 1,
        })
        .unwrap();
    drop(journal);
    let arrangement = Arrangement {
        sessions: vec![kept(2, Some("refonte")), kept(1, None)],
        shown: Some(KeptId::new(1)),
    };
    archive.arrange(&arrangement).unwrap();

    let shelf = archive.restore(&[]);

    assert_eq!(shelf.shown, Some(KeptId::new(1)));
    assert_eq!(
        shelf.sessions,
        [
            Restored {
                session: kept(2, Some("refonte")),
                records: vec![asked(0, "Salut"), heard(10, "Bonjour")],
            },
            Restored {
                session: kept(1, None),
                records: Vec::new(),
            },
        ]
    );
    assert_eq!(
        archive
            .journal(KeptId::new(2))
            .recall_memory()
            .map(|memory| memory.state),
        Some(b"remembered".to_vec())
    );
    assert_eq!(archive.journal(KeptId::new(1)).recall_memory(), None);
}

#[test]
fn forgets_the_sessions_closed_but_not_those_of_this_launch() {
    let folder = ScratchFolder::new("archive-forget");
    let archive = FileArchive::new(Some(sessions_in(&folder)));
    for id in 1..=3 {
        archive
            .journal(KeptId::new(id))
            .write(&asked(0, "a"))
            .unwrap();
    }
    archive
        .arrange(&Arrangement {
            sessions: vec![kept(1, None)],
            shown: None,
        })
        .unwrap();
    folder.write("sessions/notes/keep.txt", "not a session");

    let shelf = archive.restore(&[KeptId::new(3)]);

    let sessions = sessions_in(&folder);
    assert_eq!(shelf.sessions.len(), 1);
    assert!(sessions.join("0000000000000001").exists());
    assert!(!sessions.join("0000000000000002").exists());
    assert!(sessions.join("0000000000000003").exists());
    assert!(sessions.join("notes/keep.txt").exists());
}

#[test]
fn forgets_nothing_when_its_index_cannot_be_read_and_sets_it_aside() {
    let folder = ScratchFolder::new("archive-damaged");
    let archive = FileArchive::new(Some(sessions_in(&folder)));
    archive
        .journal(KeptId::new(1))
        .write(&asked(0, "a"))
        .unwrap();
    folder.write("sessions/index.json", "{damaged");

    let shelf = archive.restore(&[]);

    assert_eq!(shelf, Shelf::default());
    assert!(sessions_in(&folder).join("0000000000000001").exists());
    assert!(!sessions_in(&folder).join(INDEX).exists());
    assert_eq!(
        fs::read_to_string(sessions_in(&folder).join("index.json.unreadable")).unwrap(),
        "{damaged"
    );
}

#[test]
fn a_launch_after_an_unreadable_index_leaves_the_sessions_it_listed_on_the_disk() {
    let folder = ScratchFolder::new("archive-two-launches");
    let first = FileArchive::new(Some(sessions_in(&folder)));
    first.journal(KeptId::new(1)).write(&asked(0, "a")).unwrap();
    first
        .arrange(&Arrangement {
            sessions: vec![kept(1, None)],
            shown: None,
        })
        .unwrap();
    drop(first);
    folder.write("sessions/index.json", r#"{"format":2,"sessions":[]}"#);
    let second = FileArchive::new(Some(sessions_in(&folder)));
    assert_eq!(second.restore(&[KeptId::new(2)]), Shelf::default());
    second
        .journal(KeptId::new(2))
        .write(&asked(0, "b"))
        .unwrap();
    second
        .arrange(&Arrangement {
            sessions: vec![kept(2, None)],
            shown: None,
        })
        .unwrap();
    drop(second);

    let shelf = FileArchive::new(Some(sessions_in(&folder))).restore(&[]);

    assert_eq!(shelf.sessions.len(), 1);
    assert_eq!(shelf.sessions[0].session.id, KeptId::new(2));
    assert!(sessions_in(&folder).join("0000000000000001").exists());
    assert_eq!(
        fs::read_to_string(sessions_in(&folder).join("index.json.unreadable")).unwrap(),
        r#"{"format":2,"sessions":[]}"#
    );
}

#[test]
fn an_index_larger_than_it_reads_is_set_aside_not_taken_for_no_index() {
    let folder = ScratchFolder::new("archive-large-index");
    let archive = FileArchive::new(Some(sessions_in(&folder)));
    archive
        .journal(KeptId::new(1))
        .write(&asked(0, "a"))
        .unwrap();
    let padding = " ".repeat(usize::try_from(LARGEST_INDEX).unwrap());
    folder.write(
        "sessions/index.json",
        &format!(r#"{{"format":1,"sessions":[]{padding}}}"#),
    );

    assert_eq!(archive.restore(&[]), Shelf::default());
    assert!(sessions_in(&folder).join("index.json.unreadable").exists());
    assert!(sessions_in(&folder).join("0000000000000001").exists());
}

#[test]
fn leaves_on_the_disk_a_session_no_index_listed() {
    let folder = ScratchFolder::new("archive-listed-nowhere");
    let archive = FileArchive::new(Some(sessions_in(&folder)));
    archive.arrange(&Arrangement::default()).unwrap();
    folder.write("sessions/0000000000000007/journal", "{\"journal\":1}\n");

    let shelf = archive.restore(&[]);

    assert_eq!(shelf, Shelf::default());
    assert!(sessions_in(&folder).join("0000000000000007").exists());
}

#[test]
fn forgets_a_restored_session_closed_at_the_launch_after() {
    let folder = ScratchFolder::new("archive-restored-closed");
    let first = FileArchive::new(Some(sessions_in(&folder)));
    for id in [1, 2] {
        first
            .journal(KeptId::new(id))
            .write(&asked(0, "a"))
            .unwrap();
    }
    first
        .arrange(&Arrangement {
            sessions: vec![kept(1, None), kept(2, None)],
            shown: None,
        })
        .unwrap();
    drop(first);
    let second = FileArchive::new(Some(sessions_in(&folder)));
    assert_eq!(second.restore(&[]).sessions.len(), 2);
    second
        .arrange(&Arrangement {
            sessions: vec![kept(1, None)],
            shown: None,
        })
        .unwrap();
    drop(second);

    let shelf = FileArchive::new(Some(sessions_in(&folder))).restore(&[]);

    assert_eq!(shelf.sessions.len(), 1);
    assert!(sessions_in(&folder).join("0000000000000001").exists());
    assert!(!sessions_in(&folder).join("0000000000000002").exists());
}

#[test]
fn a_second_dot_keeps_nothing() {
    let folder = ScratchFolder::new("archive-second");
    let first = FileArchive::new(Some(sessions_in(&folder)));
    first
        .arrange(&Arrangement {
            sessions: vec![kept(1, None)],
            shown: None,
        })
        .unwrap();

    let second = FileArchive::new(Some(sessions_in(&folder)));

    assert_eq!(second.restore(&[]), Shelf::default());
    assert!(second.arrange(&Arrangement::default()).is_err());
    assert!(
        second
            .journal(KeptId::new(1))
            .write(&heard(0, "a"))
            .is_err()
    );
    assert_eq!(first.restore(&[]).sessions.len(), 1);
}

#[test]
fn keeps_its_index_for_its_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let folder = ScratchFolder::new("archive-private");

    FileArchive::new(Some(sessions_in(&folder)))
        .arrange(&Arrangement::default())
        .unwrap();

    let mode = |path: PathBuf| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(sessions_in(&folder)), 0o700);
    assert_eq!(mode(sessions_in(&folder).join(INDEX)), 0o600);
}

#[test]
fn counts_the_session_folders_listed_nowhere_and_leaves_them() {
    let folder = ScratchFolder::new("archive-nowhere");
    let sessions = sessions_in(&folder);
    for id in [
        "0000000000000001",
        "0000000000000002",
        "0000000000000003",
        "notes",
    ] {
        fs::create_dir_all(sessions.join(id)).unwrap();
    }
    let arrangement = Arrangement {
        sessions: vec![kept(1, None)],
        shown: None,
    };

    let orphans = listed_nowhere(&sessions, &arrangement, &[KeptId::new(2)]);
    let none = listed_nowhere(&sessions, &arrangement, &[KeptId::new(2), KeptId::new(3)]);

    assert_eq!(orphans, Some(1));
    assert_eq!(none, None);
    assert_eq!(
        listed_nowhere(&sessions.join("gone"), &arrangement, &[]),
        None
    );
    assert!(sessions.join("0000000000000003").exists());
}

#[test]
fn never_forgets_a_closed_session_listed_again_or_alive() {
    let folder = ScratchFolder::new("archive-listed-again");
    let sessions = sessions_in(&folder);
    for id in ["0000000000000001", "0000000000000002", "0000000000000003"] {
        fs::create_dir_all(sessions.join(id)).unwrap();
    }
    let arrangement = Arrangement {
        sessions: vec![kept(2, None)],
        shown: None,
    };
    let closed = [KeptId::new(1), KeptId::new(2), KeptId::new(3)];

    let stuck = forget(&sessions, &closed, &arrangement, &[KeptId::new(3)]);

    assert!(stuck.is_empty());
    assert!(!sessions.join("0000000000000001").exists());
    assert!(sessions.join("0000000000000002").exists());
    assert!(sessions.join("0000000000000003").exists());
}

#[test]
fn tells_which_closed_sessions_it_could_not_forget_but_not_those_already_gone() {
    use std::os::unix::fs::PermissionsExt;

    let folder = ScratchFolder::new("archive-stuck");
    let sessions = sessions_in(&folder);
    fs::create_dir_all(sessions.join("0000000000000001/inside")).unwrap();
    let locked = sessions.join("0000000000000001");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();
    let closed = [KeptId::new(1), KeptId::new(9)];

    let stuck: Vec<KeptId> = forget(&sessions, &closed, &Arrangement::default(), &[])
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();

    assert_eq!(stuck, [KeptId::new(1)]);
}
