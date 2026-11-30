use std::sync::mpsc;

use super::budget::MOST_QUEUED_BYTES;
use super::*;

#[test]
fn hands_each_whole_line_over_then_the_end() {
    let (sender, receiver) = mpsc::sync_channel(1_024);

    read_lines(&b"one\ntwo\n"[..], &sender);

    let arrived: Vec<String> = receiver
        .try_iter()
        .map(|incoming| match incoming {
            Incoming::Line(line) => String::from_utf8(line.to_vec()).unwrap(),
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
            Incoming::Line(line) => Some(line.to_vec()),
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
fn names_a_live_command_once_then_hands_over_its_pieces_alone() {
    let (sender, receiver) = mpsc::sync_channel(QUEUED);
    let budget = Arc::new(Budget::default());
    let named = Mutex::new(Vec::new());
    let piece = |bytes: &'static [u8]| LivePiece {
        connection: 3,
        command: "ls",
        bytes,
    };

    forward_piece(piece(b"a\n"), (&sender, &budget, &named));
    forward_piece(piece(b"b\n"), (&sender, &budget, &named));
    forward_piece(piece(b""), (&sender, &budget, &named));

    let arrived: Vec<(u64, Option<String>, Vec<u8>)> = receiver
        .try_iter()
        .map(|incoming| match incoming {
            Incoming::Piece {
                connection,
                command,
                bytes,
            } => (connection, command, bytes.to_vec()),
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(
        arrived,
        [
            (3, Some("ls".to_owned()), b"a\n".to_vec()),
            (3, None, b"b\n".to_vec()),
            (3, None, Vec::new()),
        ]
    );
    assert!(named.lock().unwrap().is_empty());
    assert!(budget.take(MOST_QUEUED_BYTES));
}

#[test]
fn drops_a_live_piece_without_room_before_copying_it() {
    let (sender, receiver) = mpsc::sync_channel(QUEUED);
    let budget = Arc::new(Budget::default());
    assert!(budget.take(MOST_QUEUED_BYTES));
    let named = Mutex::new(Vec::new());

    forward_piece(
        LivePiece {
            connection: 0,
            command: "ls",
            bytes: b"a\n",
        },
        (&sender, &budget, &named),
    );

    assert!(receiver.try_recv().is_err());
    assert!(named.lock().unwrap().is_empty());
}

#[test]
fn gives_back_what_a_line_held_once_it_is_read() {
    let (sender, receiver) = mpsc::sync_channel(QUEUED);
    let budget = Arc::new(Budget::default());

    read_lines_within(&b"one\ntwo\n"[..], &sender, Some(&budget));
    let room_while_held = budget.take(MOST_QUEUED_BYTES);
    let arrived: Vec<Incoming> = receiver.try_iter().collect();
    drop(arrived);

    assert!(!room_while_held);
    assert!(budget.take(MOST_QUEUED_BYTES));
}
