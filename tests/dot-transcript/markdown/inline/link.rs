use super::*;

fn found(text: Range<usize>, address: Range<usize>, end: usize) -> Link {
    Link::Found { text, address, end }
}

#[test]
fn finds_the_words_and_the_address_of_a_link() {
    let raw = "a [b](c) d";

    assert_eq!(
        Brackets::default().link_at(raw, 2, false),
        found(3..4, 6..7, 8)
    );
}

#[test]
fn keeps_parentheses_that_pair_inside_an_address() {
    let raw = "[w](a(b)c)";

    assert_eq!(
        Brackets::default().link_at(raw, 0, false),
        found(1..2, 4..9, 10)
    );
}

#[test]
fn makes_no_link_of_brackets_without_an_address() {
    assert_eq!(Brackets::default().link_at("[a] b", 0, true), Link::Not);
    assert_eq!(Brackets::default().link_at("[a](b c)", 0, true), Link::Not);
}

#[test]
fn waits_for_the_rest_of_a_link_only_while_more_may_come() {
    for raw in ["[a", "[a]", "[a](b"] {
        assert_eq!(Brackets::default().link_at(raw, 0, true), Link::Waiting);
        assert_eq!(Brackets::default().link_at(raw, 0, false), Link::Not);
    }
}

#[test]
fn waits_for_no_link_longer_than_the_longest() {
    let long = format!("[{}", "a".repeat(LONGEST_LINK));
    let just = format!("[{}", "a".repeat(LONGEST_LINK - 1));

    assert_eq!(Brackets::default().link_at(&long, 0, true), Link::Not);
    assert_eq!(Brackets::default().link_at(&just, 0, true), Link::Waiting);
}

#[test]
fn takes_no_address_that_runs_past_the_longest_link() {
    let raw = format!("[a]({})", "b".repeat(LONGEST_LINK));

    assert_eq!(Brackets::default().link_at(&raw, 0, false), Link::Not);
}

#[test]
fn skips_an_escaped_bracket() {
    assert_eq!(first_unescaped(r"a\]b]", 0, ']'), Some(4));
    assert_eq!(first_unescaped(r"a\\]", 0, ']'), Some(3));
    assert_eq!(first_unescaped("abc", 0, ']'), None);
}

#[test]
fn finds_the_next_bracket_again_past_the_one_it_knew() {
    let raw = "[a] [b](u)";
    let mut brackets = Brackets::default();

    assert_eq!(brackets.link_at(raw, 0, false), Link::Not);
    assert_eq!(brackets.link_at(raw, 4, false), found(5..6, 8..9, 10));
}

#[test]
fn remembers_a_bracket_still_ahead() {
    let raw = "[[a](u)";
    let mut brackets = Brackets::default();

    assert_eq!(brackets.link_at(raw, 0, false), found(1..3, 5..6, 7));
    assert_eq!(brackets.link_at(raw, 1, false), found(2..3, 5..6, 7));
}

#[test]
fn waits_by_the_length_from_the_bracket_on() {
    let raw = format!("{}[{}", "x".repeat(10), "a".repeat(LONGEST_LINK - 1));

    assert_eq!(Brackets::default().link_at(&raw, 10, true), Link::Waiting);
}

#[test]
fn takes_an_address_that_ends_at_the_longest_link() {
    let raw = format!("[a]({})", "b".repeat(LONGEST_LINK - 4));

    assert_eq!(
        Brackets::default().link_at(&raw, 0, false),
        found(1..2, 4..LONGEST_LINK, LONGEST_LINK + 1)
    );
}

#[test]
fn reuses_the_bracket_it_found_for_the_brackets_before_it() {
    let raw = "[ab[]";
    let mut brackets = Brackets::default();

    brackets.closing(raw, 0);
    assert_eq!(brackets.known, Some((1, Some(4))));
    assert_eq!(brackets.closing(raw, 3), Some(4));
    assert_eq!(brackets.known, Some((1, Some(4))));
}

#[test]
fn looks_again_for_a_bracket_before_the_one_it_knew() {
    let raw = "[a] [b]";
    let mut brackets = Brackets::default();

    assert_eq!(brackets.closing(raw, 4), Some(6));
    assert_eq!(brackets.closing(raw, 0), Some(2));
    assert_eq!(brackets.known, Some((1, Some(2))));
    assert_eq!(brackets.closing(raw, 4), Some(6));
    assert_eq!(brackets.known, Some((5, Some(6))));
}
