use dot_api::{Detail, FileChange};

use super::*;
use crate::neighbours::tests::{Scratch, Seen, Witness};

fn started(id: &str, kind: ToolKind, subject: &str) -> ReplyEvent {
    ReplyEvent::ToolStarted {
        id: id.to_owned(),
        tool: ToolUse {
            kind,
            subject: subject.to_owned(),
        },
    }
}

fn ended(id: &str, end: ToolEnd) -> ReplyEvent {
    ReplyEvent::ToolEnded {
        id: id.to_owned(),
        end,
    }
}

#[test]
fn records_a_file_read_once_the_reading_ended_well() {
    let scratch = Scratch::new("sightings-read");
    let file = scratch.file("a.rs");
    let witness = Witness::default();
    let mut sightings = Sightings::new(&witness, Some(scratch.0.clone()));

    sightings.notice(&started("t1", ToolKind::Read, "a.rs"));
    let before = witness.seen();
    sightings.notice(&ended("t1", ToolEnd::Done(Detail::Lines(3))));

    assert_eq!(before, []);
    assert_eq!(witness.seen(), [Seen::Read(file)]);
    assert_eq!(sightings.reading, []);
}

#[test]
fn a_reading_that_failed_or_was_stopped_records_nothing() {
    let scratch = Scratch::new("sightings-failed");
    scratch.file("a.rs");
    let witness = Witness::default();
    let mut sightings = Sightings::new(&witness, Some(scratch.0.clone()));

    sightings.notice(&started("t1", ToolKind::Read, "a.rs"));
    sightings.notice(&started("t2", ToolKind::Read, "a.rs"));
    sightings.notice(&ended("t1", ToolEnd::Failed));
    sightings.notice(&ended("t2", ToolEnd::Stopped));

    assert_eq!(witness.seen(), []);
    assert_eq!(sightings.reading, []);
}

#[test]
fn only_reading_tools_count_as_reads() {
    let scratch = Scratch::new("sightings-kinds");
    scratch.file("a.rs");
    let witness = Witness::default();
    let mut sightings = Sightings::new(&witness, Some(scratch.0.clone()));

    sightings.notice(&started("t1", ToolKind::Write, "a.rs"));
    sightings.notice(&started("t2", ToolKind::Run, "cat a.rs"));
    sightings.notice(&ended("t1", ToolEnd::Done(Detail::Nothing)));
    sightings.notice(&ended("t2", ToolEnd::Done(Detail::Exit(0))));
    sightings.notice(&ended("unknown", ToolEnd::Done(Detail::Nothing)));
    sightings.notice(&ReplyEvent::Text("a.rs".to_owned()));

    assert_eq!(witness.seen(), []);
}

#[test]
fn reads_of_an_agent_count_like_claude_s() {
    let scratch = Scratch::new("sightings-agent");
    let file = scratch.file("b.rs");
    let witness = Witness::default();
    let mut sightings = Sightings::new(&witness, Some(scratch.0.clone()));
    let agent = |event| ReplyEvent::Agent {
        id: "a1".to_owned(),
        event,
    };

    sightings.notice(&agent(AgentEvent::ToolStarted {
        id: "a1-t1".to_owned(),
        tool: ToolUse {
            kind: ToolKind::Read,
            subject: file.to_string_lossy().into_owned(),
        },
    }));
    sightings.notice(&agent(AgentEvent::ToolEnded {
        id: "a1-t1".to_owned(),
        end: ToolEnd::Done(Detail::Lines(1)),
    }));

    assert_eq!(witness.seen(), [Seen::Read(file)]);
}

#[test]
fn records_every_change_a_tool_made() {
    let scratch = Scratch::new("sightings-changed");
    let file = scratch.file("c.rs");
    let witness = Witness::default();
    let mut sightings = Sightings::new(&witness, Some(scratch.0.clone()));

    sightings.notice(&ReplyEvent::ToolChanged {
        id: "t1".to_owned(),
        change: Box::new(FileChange::between("c.rs", "a\n", "b\n", false)),
    });

    assert_eq!(witness.seen(), [Seen::Wrote(file)]);
}
