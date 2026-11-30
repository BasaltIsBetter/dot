use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;

use super::*;
use crate::git::tests::ScratchFolder;

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn reads_an_ordinary_file_up_to_its_bound() {
    let folder = ScratchFolder::new("private-read");
    let path = folder.write("a", "abcdef");

    assert_eq!(read_at_most(&path, 4), Some(b"abcd".to_vec()));
    assert_eq!(read_at_most(&path, 6), Some(b"abcdef".to_vec()));
    assert_eq!(read_at_most(&path, 60), Some(b"abcdef".to_vec()));
}

#[test]
fn reads_nothing_that_is_not_an_ordinary_file() {
    let folder = ScratchFolder::new("private-not-a-file");

    assert_eq!(read_at_most(folder.path(), 10), None);
    assert_eq!(read_at_most(&folder.path().join("missing"), 10), None);
    assert!(open_ordinary(folder.path()).is_none());
}

#[test]
fn writes_a_whole_file_for_its_owner_only() {
    let parent = ScratchFolder::new("private-write");
    let folder = parent.path().join("deep/Dot");

    write_whole(&folder, "kept", |file| file.write_all(b"one")).unwrap();
    write_whole(&folder, "kept", |file| file.write_all(b"two")).unwrap();

    assert_eq!(fs::read(folder.join("kept")).unwrap(), b"two");
    assert_eq!(mode_of(&folder), PRIVATE_FOLDER);
    assert_eq!(mode_of(&folder.join("kept")), PRIVATE_FILE);
    assert!(!folder.join(format!("kept{BEING_WRITTEN}")).exists());
}

#[test]
fn a_write_that_fails_leaves_the_file_before_it_whole() {
    let folder = ScratchFolder::new("private-failed");
    write_whole(folder.path(), "kept", |file| file.write_all(b"before")).unwrap();

    let failed = write_whole(folder.path(), "kept", |file| {
        file.write_all(b"half")?;
        Err(io::Error::other("the disk is full"))
    });

    assert_eq!(failed.unwrap_err().to_string(), "the disk is full");
    assert_eq!(fs::read(folder.path().join("kept")).unwrap(), b"before");
}

#[test]
fn tells_a_missing_file_from_one_it_cannot_read() {
    let folder = ScratchFolder::new("private-kept");
    let path = folder.write("a", "abcdef");

    assert_eq!(read_kept(&path, 6).unwrap(), Some(b"abcdef".to_vec()));
    assert_eq!(read_kept(&folder.path().join("missing"), 6).unwrap(), None);
    assert!(read_kept(&path, 5).is_err());
    assert!(read_kept(folder.path(), 6).is_err());
}

#[test]
fn sets_a_file_aside_under_its_unreadable_name() {
    let folder = ScratchFolder::new("private-aside");
    let path = folder.write("index.json", "{damaged");

    set_aside(&path).unwrap();

    assert!(!path.exists());
    assert_eq!(
        fs::read_to_string(folder.path().join(format!("index.json{SET_ASIDE}"))).unwrap(),
        "{damaged"
    );
}

#[test]
fn writes_a_shared_file_under_a_name_of_its_process() {
    let folder = ScratchFolder::new("private-shared");

    write_shared(folder.path(), "prompts.json", |file| file.write_all(b"one")).unwrap();

    assert_eq!(
        fs::read(folder.path().join("prompts.json")).unwrap(),
        b"one"
    );
    assert_eq!(mode_of(&folder.path().join("prompts.json")), PRIVATE_FILE);
    let left: Vec<_> = fs::read_dir(folder.path()).unwrap().collect();
    assert_eq!(left.len(), 1);
    assert_eq!(
        being_written_by("prompts.json", 42),
        format!("prompts.json.42{BEING_WRITTEN}")
    );
}

#[test]
fn forgets_only_the_stale_writes_of_other_processes_of_the_same_file() {
    let folder = ScratchFolder::new("private-stale");
    let ours = being_written_by("prompts.json", 1);
    for name in [
        ours.as_str(),
        "prompts.json.2.new",
        "prompts.json.x.new",
        "prompts.json..new",
        "settings.json.2.new",
        "prompts.json",
    ] {
        folder.write(name, "x");
    }
    let written = |name: &str| {
        fs::metadata(folder.path().join(name))
            .unwrap()
            .modified()
            .unwrap()
    };
    let newest = fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| written(&entry.unwrap().file_name().into_string().unwrap()))
        .max()
        .unwrap();

    forget_stale_writes(
        folder.path(),
        "prompts.json",
        &ours,
        written("prompts.json.2.new") + STALE_WRITE / 2,
    );
    assert!(folder.path().join("prompts.json.2.new").exists());
    forget_stale_writes(folder.path(), "prompts.json", &ours, newest + STALE_WRITE);

    let mut left: Vec<String> = fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    assert_eq!(
        left,
        [
            "prompts.json",
            "prompts.json..new",
            ours.as_str(),
            "prompts.json.x.new",
            "settings.json.2.new"
        ]
    );
}
