use super::*;

fn star(length: usize, around: [Option<char>; 2]) -> Run {
    Run::new(STAR, length, around, false)
}

#[test]
fn tells_spaces_punctuation_and_the_rest_apart() {
    assert_eq!(side_of(None), Side::Space);
    assert_eq!(side_of(Some(' ')), Side::Space);
    assert_eq!(side_of(Some('\u{a0}')), Side::Space);
    assert_eq!(side_of(Some('a')), Side::Other);
    assert_eq!(side_of(Some('é')), Side::Other);
    assert_eq!(side_of(Some('9')), Side::Other);
    assert_eq!(side_of(Some('.')), Side::Punctuation);
    assert_eq!(side_of(Some('→')), Side::Punctuation);
}

#[test]
fn flanks_on_the_left_before_a_word() {
    assert!(is_left_flanking(Side::Space, Side::Other));
    assert!(is_left_flanking(Side::Other, Side::Other));
    assert!(is_left_flanking(Side::Space, Side::Punctuation));
    assert!(is_left_flanking(Side::Punctuation, Side::Punctuation));
    assert!(!is_left_flanking(Side::Other, Side::Space));
    assert!(!is_left_flanking(Side::Other, Side::Punctuation));
}

#[test]
fn flanks_on_the_right_after_a_word() {
    assert!(is_right_flanking(Side::Other, Side::Space));
    assert!(is_right_flanking(Side::Other, Side::Other));
    assert!(is_right_flanking(Side::Punctuation, Side::Space));
    assert!(is_right_flanking(Side::Punctuation, Side::Punctuation));
    assert!(!is_right_flanking(Side::Space, Side::Other));
    assert!(!is_right_flanking(Side::Punctuation, Side::Other));
}

#[test]
fn opens_and_closes_stars_inside_a_word() {
    let run = star(1, [Some('a'), Some('b')]);

    assert!(run.can_open);
    assert!(run.can_close);
}

#[test]
fn neither_opens_nor_closes_underscores_inside_a_word() {
    let run = Run::new(UNDERSCORE, 1, [Some('a'), Some('b')], false);

    assert!(!run.can_open);
    assert!(!run.can_close);
}

#[test]
fn opens_an_underscore_after_punctuation_and_closes_one_before_it() {
    let opening = Run::new(UNDERSCORE, 1, [Some('('), Some('a')], false);
    let closing = Run::new(UNDERSCORE, 1, [Some('a'), Some('.')], false);

    assert!(opening.can_open && !opening.can_close);
    assert!(closing.can_close && !closing.can_open);
}

#[test]
fn never_opens_a_run_whose_next_character_has_not_arrived() {
    let run = star(2, [Some('a'), None]);
    let waiting = Run::new(STAR, 2, [Some('a'), None], true);

    assert!(run.can_close && !run.can_open);
    assert!(waiting.can_close && !waiting.can_open);
}

#[test]
fn counts_only_double_tildes_as_runs() {
    assert!(!counts_as_run(TILDE, 1));
    assert!(counts_as_run(TILDE, 2));
    assert!(!counts_as_run(TILDE, 3));
    assert!(counts_as_run(STAR, 5));
    assert!(counts_as_run(UNDERSCORE, 1));
}

#[test]
fn tells_the_delimiters() {
    assert!(is_delimiter('*') && is_delimiter('_') && is_delimiter('~'));
    assert!(!is_delimiter('`') && !is_delimiter('a'));
}

#[test]
fn skips_an_opener_the_rule_of_three_forbids() {
    let opener = star(1, [None, Some('a')]);
    let both = star(2, [Some('a'), Some('b')]);

    assert!(!opener.fits(&both));
    assert!(both.fits(&star(2, [Some('c'), None])));
    assert!(star(3, [Some('a'), Some('b')]).fits(&star(3, [Some('c'), Some('d')])));
    assert!(!Run::new(TILDE, 2, [None, Some('a')], false).fits(&star(2, [Some('a'), None])));
}

#[test]
fn only_a_lone_tilde_may_still_grow_into_a_run() {
    assert!(may_grow_into_a_run(TILDE, 1));
    assert!(!may_grow_into_a_run(TILDE, STRIKE_LENGTH));
    assert!(!may_grow_into_a_run(TILDE, 3));
    assert!(!may_grow_into_a_run(STAR, 1));
    assert!(!may_grow_into_a_run(UNDERSCORE, 1));
}
