use proptest::prelude::*;

use super::*;

fn score(name: &str, query: &str) -> Option<u8> {
    matched(name, query).map(|found| found.score)
}

#[test]
fn an_empty_query_matches_everything_with_nothing_marked() {
    assert_eq!(
        matched("rust-router", ""),
        Some(Match {
            score: 0,
            hits: Vec::new()
        })
    );
}

#[test]
fn ranks_the_start_of_the_name_then_a_segment_then_the_middle() {
    assert_eq!(score("rust-router", "rust"), Some(PREFIX));
    assert_eq!(score("rust-router", "router"), Some(SEGMENT));
    assert_eq!(score("figma:use", "use"), Some(SEGMENT));
    assert_eq!(score("rust-router", "out"), Some(SUBSTRING));
    const {
        assert!(
            PREFIX > SEGMENT && SEGMENT > INITIALS && INITIALS > SUBSTRING && SUBSTRING > SCATTERED
        );
    }
}

#[test]
fn matches_initials_then_scattered_letters() {
    let initials = matched("m06-error-handling", "meh").unwrap();
    assert_eq!(initials.score, INITIALS);
    assert_eq!(initials.hits, [0, 4, 10]);

    let scattered = matched("rust-router", "rtr").unwrap();
    assert_eq!(scattered.score, SCATTERED);
    assert_eq!(scattered.hits, [0, 3, 5]);
}

#[test]
fn marks_the_letters_found() {
    assert_eq!(
        matched("m13-domain-error", "err").unwrap().hits,
        [11, 12, 13]
    );
}

#[test]
fn a_lone_letter_never_matches_scattered() {
    assert_eq!(score("rust", "x"), None);
    assert_eq!(score("rust", "t"), Some(SUBSTRING));
}

#[test]
fn ignores_case_and_refuses_what_is_not_there() {
    assert_eq!(score("Rust-Router", "rust"), Some(PREFIX));
    assert_eq!(score("rust-router", "RUST"), Some(PREFIX));
    assert_eq!(score("rust-router", "zz"), None);
    assert_eq!(score("ab", "abc"), None);
}

#[test]
fn orders_by_score_then_place_then_spread_then_length() {
    let found = |name: &'static str, query: &str| (matched(name, query).unwrap(), name);
    let order = |first: &(Match, &str), second: &(Match, &str)| {
        search_order((&first.0, first.1, false), (&second.0, second.1, false))
    };

    assert_eq!(
        order(&found("err", "err"), &found("m-err", "err")),
        Ordering::Less
    );
    assert_eq!(
        order(&found("xx-err", "err"), &found("x-err", "err")),
        Ordering::Greater
    );
    assert_eq!(
        order(&found("aerr", "err"), &found("aaerr", "err")),
        Ordering::Less
    );
    assert_eq!(
        order(&found("ab-c", "abc"), &found("ab-xc", "abc")),
        Ordering::Less
    );
    assert_eq!(
        order(&found("err-a", "err"), &found("err-ab", "err")),
        Ordering::Less
    );
}

#[test]
fn a_favourite_wins_a_tie_then_the_name_does() {
    let first = matched("abc", "a").unwrap();
    let second = matched("abd", "a").unwrap();

    assert_eq!(
        search_order((&first, "abc", false), (&second, "abd", true)),
        Ordering::Greater
    );
    assert_eq!(
        search_order((&first, "abc", false), (&second, "abd", false)),
        Ordering::Less
    );
}

proptest! {
    #[test]
    fn hits_point_at_the_query_s_letters_in_order(name in "[a-z:-]{0,16}", query in "[a-z]{0,4}") {
        if let Some(found) = matched(&name, &query) {
            let letters: Vec<char> = name.chars().collect();
            prop_assert_eq!(found.hits.len(), query.chars().count());
            prop_assert!(found.hits.windows(2).all(|pair| pair[0] < pair[1]));
            for (&hit, wanted) in found.hits.iter().zip(query.chars()) {
                prop_assert_eq!(letters[hit], wanted);
            }
        }
    }
}

#[test]
fn initials_move_on_after_each_letter_found() {
    let letters: Vec<char> = "alpha-beta-apex".chars().collect();

    assert_eq!(initials(&letters, &['a', 'a']), Some(vec![0, 11]));
    assert_eq!(initials(&letters, &['a', 'a', 'a']), None);
}
