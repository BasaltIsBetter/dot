use super::*;

fn tokens(raw: &str, open: bool) -> Vec<Token> {
    Scanner::new(raw, open, false).scan(None).tokens
}

#[test]
fn counts_a_run_of_one_character() {
    assert_eq!(run_length("**a", 0, '*'), 2);
    assert_eq!(run_length("a**", 1, '*'), 2);
    assert_eq!(run_length("a", 0, '*'), 0);
}

#[test]
fn closes_backticks_only_with_as_many() {
    assert_eq!(closing_backticks("a `` b ` c", 0, 1), Some(7));
    assert_eq!(closing_backticks("a `` b", 0, 2), Some(2));
    assert_eq!(closing_backticks("a ``` b", 0, 2), None);
}

#[test]
fn cuts_text_around_what_it_finds() {
    assert_eq!(
        tokens("a `b` *c* [d](e)", false),
        vec![
            Token::Text(0..2),
            Token::Code {
                content: 3..4,
                closed: true
            },
            Token::Text(5..6),
            Token::Run { index: 0, start: 6 },
            Token::Text(7..8),
            Token::Run { index: 1, start: 8 },
            Token::Text(9..10),
            Token::Link {
                text: 11..12,
                address: 14..15
            },
        ]
    );
}

#[test]
fn keeps_what_a_backslash_escapes_as_text() {
    assert_eq!(
        tokens(r"a\*b", false),
        vec![Token::Text(0..1), Token::Text(2..4)]
    );
}

#[test]
fn keeps_a_lone_tilde_as_text() {
    assert_eq!(tokens("~5", false), vec![Token::Text(0..2)]);
}

#[test]
fn stops_at_what_it_must_wait_for() {
    assert_eq!(
        tokens("a `", true),
        vec![Token::Text(0..2), Token::Withheld]
    );
    assert_eq!(
        tokens("a [b", true),
        vec![Token::Text(0..2), Token::Withheld]
    );
    assert_eq!(
        tokens("a \\", true),
        vec![Token::Text(0..2), Token::Withheld]
    );
}

#[test]
fn says_whether_what_it_found_may_still_change() {
    let settled = |raw: &str| !Scanner::new(raw, true, false).scan(None).unsettled;

    assert!(settled("a `b` c"));
    assert!(!settled("a `b`"));
    assert!(!settled("a `b"));
    assert!(!settled("a *"));
    assert!(settled("a * b"));
    assert!(
        !Scanner::new("a `b` c", true, false)
            .scan(None)
            .runs
            .iter()
            .any(|run| run.at_end)
    );
}

#[test]
fn reads_brackets_as_text_inside_a_link() {
    let tokens = Scanner::new("a [b](c)", false, true).scan(None).tokens;

    assert_eq!(tokens, vec![Token::Text(0..8)]);
}
