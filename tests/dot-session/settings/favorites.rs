use std::collections::BTreeSet;

use proptest::prelude::*;

use super::*;

fn names(listed: &[&str]) -> Vec<String> {
    listed.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn writes_the_favourites_in_their_order_and_reads_them_back() {
    let favourites = names(&["simplify", "rust-router", "figma:figma-use"]);

    let written = written(&favourites);

    assert_eq!(
        String::from_utf8(written.clone()).unwrap(),
        "{\"favorites\":[\"simplify\",\"rust-router\",\"figma:figma-use\"]}\n"
    );
    assert_eq!(read(&written), favourites);
}

#[test]
fn keeps_each_name_once_and_none_that_could_not_be_a_name() {
    let given = names(&["a", "", "b\u{0}c", &"x".repeat(257), "a", &"y".repeat(256)]);

    assert_eq!(read(&written(&given)), names(&["a", &"y".repeat(256)]));
}

#[test]
fn keeps_at_most_1024_favourites() {
    let given: Vec<String> = (0..1_100).map(|index| format!("skill-{index}")).collect();

    assert_eq!(read(&written(&given)).len(), 1_024);
}

#[test]
fn a_damaged_file_keeps_no_favourite() {
    for written in [
        &b"not json"[..],
        b"[]",
        b"{\"favorites\":\"simplify\"}",
        b"{\"favorites\":[3, null, {\"name\":\"a\"}]}",
    ] {
        assert_eq!(read(written), Vec::<String>::new(), "{written:?}");
    }
}

#[test]
fn skips_what_is_not_a_name_and_keeps_the_rest() {
    assert_eq!(
        read(b"{\"favorites\":[3, \"simplify\", null, \"a\\nb\"]}"),
        names(&["simplify"])
    );
}

proptest! {
    #[test]
    fn any_names_survive_the_round_trip_as_names(given in prop::collection::vec("\\PC{0,12}", 0..40)) {
        let read_back = read(&written(&given));

        let mut seen = BTreeSet::new();
        for name in &read_back {
            prop_assert!(may_be_kept(name));
            prop_assert!(seen.insert(name.clone()));
            prop_assert!(given.contains(name));
        }
    }

    #[test]
    fn never_panics_on_any_bytes(bytes in prop::collection::vec(any::<u8>(), 0..256)) {
        let _ = read(&bytes);
    }
}
