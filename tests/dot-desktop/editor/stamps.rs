use super::*;

fn stamp(length: u64) -> Stamp {
    Stamp {
        length,
        ..Stamp::default()
    }
}

#[test]
fn keeps_one_stamp_per_file_the_latest() {
    let stamps = Stamps::default();

    stamps.keep("a.rs", stamp(1));
    stamps.keep("b.rs", stamp(2));
    stamps.keep("a.rs", stamp(3));

    assert_eq!(stamps.of("a.rs"), Some(stamp(3)));
    assert_eq!(stamps.of("b.rs"), Some(stamp(2)));
    assert_eq!(stamps.of("c.rs"), None);
}

#[test]
fn forgets_a_file_and_only_it() {
    let stamps = Stamps::default();
    stamps.keep("a.rs", stamp(1));
    stamps.keep("b.rs", stamp(2));

    stamps.forget("a.rs");

    assert_eq!(stamps.of("a.rs"), None);
    assert_eq!(stamps.of("b.rs"), Some(stamp(2)));
}
