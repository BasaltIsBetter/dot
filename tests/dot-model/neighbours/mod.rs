use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use dot_api::{AtWork, Briefing, Clash, Image, ImageFormat, Message, SendError, Sent};

use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Seen {
    Read(PathBuf),
    Wrote(PathBuf),
    Clash(PathBuf),
    Begin(Option<PathBuf>, String),
    End,
    Reset,
    Send(String, String),
}

#[derive(Default)]
pub(crate) struct Witness {
    pub(crate) log: Mutex<Vec<Seen>>,
    pub(crate) clash: Option<Clash>,
    pub(crate) briefing: Option<Briefing>,
    pub(crate) refusal: Option<SendError>,
}

impl Witness {
    pub(crate) fn seen(&self) -> Vec<Seen> {
        self.log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn note(&self, seen: Seen) {
        self.log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(seen);
    }
}

impl Neighbours for Witness {
    fn read(&self, file: &Path, _now: Instant) {
        self.note(Seen::Read(file.to_path_buf()));
    }

    fn wrote(&self, file: &Path, _now: Instant) {
        self.note(Seen::Wrote(file.to_path_buf()));
    }

    fn clash(&self, file: &Path, _now: Instant) -> Option<Clash> {
        self.note(Seen::Clash(file.to_path_buf()));
        self.clash.clone()
    }

    fn begin(&self, folder: Option<&Path>, prompt: &str, _now: Instant) -> Option<Briefing> {
        self.note(Seen::Begin(
            folder.map(Path::to_path_buf),
            prompt.to_owned(),
        ));
        self.briefing.clone()
    }

    fn end(&self, _now: Instant) {
        self.note(Seen::End);
    }

    fn reset(&self) {
        self.note(Seen::Reset);
    }

    fn send(&self, to: &str, text: &str) -> Result<Sent, SendError> {
        self.note(Seen::Send(to.to_owned(), text.to_owned()));
        match &self.refusal {
            Some(refusal) => Err(refusal.clone()),
            None => Ok(Sent { to: to.to_owned() }),
        }
    }
}

pub(crate) struct Scratch(pub(crate) PathBuf);

impl Scratch {
    pub(crate) fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("dot-neighbours-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        Self(fs::canonicalize(&folder).unwrap())
    }

    pub(crate) fn file(&self, name: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, "x").unwrap();
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn message(from: &str, text: &str) -> Message {
    Message {
        from: Some(from.to_owned()),
        text: text.to_owned(),
    }
}

fn prompt(text: &str) -> Prompt {
    Prompt {
        text: text.to_owned(),
        images: Vec::new(),
    }
}

#[test]
fn shows_each_message_left_and_hands_claude_the_note_after_the_prompt() {
    let scratch = Scratch::new("visit");
    let witness = Witness {
        briefing: Some(Briefing {
            at_work: Vec::new(),
            messages: vec![message("Dot", "chat.rs is mine"), message("Docs", "done")],
        }),
        ..Witness::default()
    };
    let mut events = Vec::new();
    let mut asked = prompt("fix the tests");

    let visit = Visit::begin(&witness, Some(&scratch.0), &mut asked, &mut |event| {
        events.push(event);
    });
    drop(visit);

    let started = |id: &str, subject: &str| ReplyEvent::ToolStarted {
        id: id.to_owned(),
        tool: ToolUse {
            kind: ToolKind::Message,
            subject: subject.to_owned(),
        },
    };
    let ended = |id: &str| ReplyEvent::ToolEnded {
        id: id.to_owned(),
        end: ToolEnd::Done(Detail::Nothing),
    };
    assert_eq!(
        events,
        [
            started("dot-message-0", "← Dot: chat.rs is mine"),
            ended("dot-message-0"),
            started("dot-message-1", "← Docs: done"),
            ended("dot-message-1"),
        ]
    );
    assert!(
        asked
            .text
            .starts_with("fix the tests\n\nDot: other sessions")
    );
    assert!(asked.text.contains("- From Dot: \"chat.rs is mine\""));
    assert_eq!(
        witness.seen(),
        [
            Seen::Begin(Some(scratch.0.clone()), "fix the tests".to_owned()),
            Seen::End
        ]
    );
}

#[test]
fn a_prompt_of_images_alone_gets_the_note_alone() {
    let witness = Witness {
        briefing: Some(Briefing {
            at_work: vec![AtWork {
                name: Some("Session 2".to_owned()),
                ..AtWork::default()
            }],
            messages: Vec::new(),
        }),
        ..Witness::default()
    };
    let png = b"\x89PNG\r\n\x1a\n rest".to_vec();
    let mut asked = Prompt {
        text: String::new(),
        images: vec![Image::from_bytes(png).unwrap()],
    };

    let _visit = Visit::begin(&witness, None, &mut asked, &mut |_| {});

    assert!(asked.text.starts_with("Dot: other sessions"));
    assert_eq!(asked.images[0].format(), ImageFormat::Png);
}

#[test]
fn nothing_new_leaves_the_prompt_and_the_reply_as_they_are() {
    let witness = Witness::default();
    let mut events = Vec::new();
    let mut asked = prompt("go");

    let visit = Visit::begin(&witness, None, &mut asked, &mut |event| events.push(event));

    assert_eq!(events, []);
    assert_eq!(asked.text, "go");
    assert_eq!(witness.seen(), [Seen::Begin(None, "go".to_owned())]);
    drop(visit);
    assert_eq!(witness.seen().last(), Some(&Seen::End));
}

#[test]
fn a_visit_notices_what_claude_reads() {
    let scratch = Scratch::new("notice");
    let read = scratch.file("a.rs");
    let witness = Witness::default();
    let mut visit = Visit::begin(&witness, Some(&scratch.0), &mut prompt("go"), &mut |_| {});

    visit.notice(&ReplyEvent::ToolStarted {
        id: "t1".to_owned(),
        tool: ToolUse {
            kind: ToolKind::Read,
            subject: "a.rs".to_owned(),
        },
    });
    visit.notice(&ReplyEvent::ToolEnded {
        id: "t1".to_owned(),
        end: ToolEnd::Done(Detail::Lines(1)),
    });

    assert_eq!(witness.seen()[1], Seen::Read(read));
}

#[test]
fn tells_claude_who_changed_a_file_it_wants_to_write() {
    let scratch = Scratch::new("clash");
    let file = scratch.file("main.rs");
    let witness = Witness {
        clash: Some(Clash {
            by: Some("Session 2".to_owned()),
            ago: Duration::from_secs(40),
        }),
        ..Witness::default()
    };

    let said = clash(file.to_str().unwrap(), Some(&scratch.0), &witness).unwrap();

    assert!(
        said.contains("Session 2 changed main.rs 40 s ago"),
        "{said}"
    );
    assert_eq!(witness.seen(), [Seen::Clash(file)]);
}

#[test]
fn no_clash_and_no_place_say_nothing() {
    let scratch = Scratch::new("no-clash");
    let file = scratch.file("main.rs");
    let witness = Witness::default();

    assert_eq!(
        clash(file.to_str().unwrap(), Some(&scratch.0), &witness),
        None
    );
    assert_eq!(clash("main.rs", None, &witness), None);
    assert_eq!(witness.seen(), [Seen::Clash(file)]);
}

#[test]
fn a_file_that_is_not_there_never_clashes_whoever_was_granted_to_write_it() {
    let scratch = Scratch::new("gone");
    let witness = Witness {
        clash: Some(Clash {
            by: Some("Session 2".to_owned()),
            ago: Duration::from_secs(5),
        }),
        ..Witness::default()
    };

    let said = clash("never-written.rs", Some(&scratch.0), &witness);

    assert_eq!(said, None);
    assert_eq!(witness.seen(), []);
}

#[test]
fn records_a_write_under_the_file_s_true_path() {
    let scratch = Scratch::new("wrote");
    let file = scratch.file("main.rs");
    let witness = Witness::default();

    wrote("main.rs", Some(&scratch.0), &witness);
    wrote("", Some(&scratch.0), &witness);

    assert_eq!(witness.seen(), [Seen::Wrote(file)]);
}

#[test]
fn locates_a_file_by_its_true_path() {
    let scratch = Scratch::new("located");
    let file = scratch.file("a.rs");
    let through = scratch.0.join("link");
    std::os::unix::fs::symlink(&scratch.0, &through).unwrap();

    assert_eq!(located("a.rs", Some(&scratch.0)), Some(file.clone()));
    assert_eq!(located("link/a.rs", Some(&scratch.0)), Some(file.clone()));
    assert_eq!(located(file.to_str().unwrap(), None), Some(file));
    assert_eq!(
        located("link/new.rs", Some(&scratch.0)),
        Some(scratch.0.join("new.rs"))
    );
    assert_eq!(
        located("/nowhere/at/all.rs", None),
        Some(PathBuf::from("/nowhere/at/all.rs"))
    );
    assert_eq!(located("a.rs", None), None);
    assert_eq!(located("", Some(&scratch.0)), None);
    assert_eq!(located("/", None), Some(PathBuf::from("/")));
}
