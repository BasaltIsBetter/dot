use std::sync::mpsc;
use std::time::Duration;

use super::*;
use crate::claude_code::listen::channel::{Kept, QUEUED};

fn early_until(incoming: &Receiver<Incoming>, until: Instant) -> Early<'_> {
    Early {
        incoming,
        until,
        kept: Vec::new(),
        ended: false,
    }
}

fn line(bytes: &[u8]) -> Incoming {
    Incoming::Line(Kept::new(bytes.to_vec()))
}

#[test]
fn hands_over_each_line_and_keeps_what_is_not_one() {
    let (sender, receiver) = mpsc::sync_channel(QUEUED);
    sender.send(line(b"one")).unwrap();
    sender
        .send(Incoming::Piece {
            connection: 1,
            command: Some("ls".to_owned()),
            bytes: Kept::new(b"a".to_vec()),
        })
        .unwrap();
    sender.send(line(b"two")).unwrap();
    let mut early = Early::new(&receiver);

    assert_eq!(early.next_line(), Some(b"one".to_vec()));
    assert_eq!(early.next_line(), Some(b"two".to_vec()));
    assert!(matches!(
        early.kept[..],
        [Incoming::Piece { connection: 1, .. }]
    ));
}

#[test]
fn keeps_the_end_and_reads_nothing_after_it() {
    let (sender, receiver) = mpsc::sync_channel(QUEUED);
    sender.send(Incoming::Ended(Ok(()))).unwrap();
    sender.send(line(b"late")).unwrap();
    let mut early = Early::new(&receiver);

    assert_eq!(early.next_line(), None);
    assert_eq!(early.next_line(), None);
    assert!(matches!(early.kept[..], [Incoming::Ended(Ok(()))]));
}

#[test]
fn reads_nothing_once_its_time_is_up() {
    let (sender, receiver) = mpsc::sync_channel::<Incoming>(QUEUED);
    let mut early = early_until(&receiver, Instant::now());
    let started = Instant::now();

    let read = early.next_line();

    assert_eq!(read, None);
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(early.kept.is_empty());
    drop(sender);
}

#[test]
fn reads_nothing_once_no_one_writes() {
    let (sender, receiver) = mpsc::sync_channel::<Incoming>(QUEUED);
    drop(sender);
    let mut early = Early::new(&receiver);
    let started = Instant::now();

    assert_eq!(early.next_line(), None);
    assert!(started.elapsed() < Duration::from_secs(1));
}
