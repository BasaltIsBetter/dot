use std::sync::mpsc;
use std::time::Duration;

use super::*;

#[test]
fn hands_each_whole_line_over_then_the_end() {
    let (sender, receiver) = mpsc::sync_channel(1_024);

    read_lines(&b"one\ntwo\n"[..], &sender);

    let arrived: Vec<String> = receiver
        .try_iter()
        .map(|incoming| match incoming {
            Incoming::Line(line) => String::from_utf8(line).unwrap(),
            Incoming::Ended(Ok(())) => "end".to_owned(),
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(arrived, ["one", "two", "end"]);
}

#[test]
fn skips_a_line_longer_than_it_keeps() {
    let (sender, receiver) = mpsc::sync_channel(1_024);
    let mut bytes = vec![b'x'; LONGEST_LINE + 1];
    bytes.extend_from_slice(b"\nkept\n");

    read_lines(bytes.as_slice(), &sender);

    let lines: Vec<Vec<u8>> = receiver
        .try_iter()
        .filter_map(|incoming| match incoming {
            Incoming::Line(line) => Some(line),
            _ => None,
        })
        .collect();
    assert_eq!(lines, [b"kept".to_vec()]);
}

#[test]
fn stops_reading_once_nobody_listens() {
    let (sender, receiver) = mpsc::sync_channel(1_024);
    drop(receiver);

    read_lines(&b"one\ntwo\n"[..], &sender);
}

#[test]
fn turns_a_live_piece_into_what_the_listener_reads() {
    let piece = LivePiece {
        connection: 3,
        command: "ls",
        bytes: b"a\n",
    };

    let Incoming::Piece {
        connection,
        command,
        bytes,
    } = piece_of(piece)
    else {
        panic!("not a piece");
    };

    assert_eq!(
        (connection, command.as_str(), bytes.as_slice()),
        (3, "ls", &b"a\n"[..])
    );
}

fn early_until(incoming: &Receiver<Incoming>, until: Instant) -> Early<'_> {
    Early {
        incoming,
        until,
        kept: Vec::new(),
        ended: false,
    }
}

#[test]
fn hands_over_each_line_and_keeps_what_is_not_one() {
    let (sender, receiver) = mpsc::sync_channel(QUEUED);
    sender.send(Incoming::Line(b"one".to_vec())).unwrap();
    sender
        .send(Incoming::Piece {
            connection: 1,
            command: "ls".to_owned(),
            bytes: b"a".to_vec(),
        })
        .unwrap();
    sender.send(Incoming::Line(b"two".to_vec())).unwrap();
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
    sender.send(Incoming::Line(b"late".to_vec())).unwrap();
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
