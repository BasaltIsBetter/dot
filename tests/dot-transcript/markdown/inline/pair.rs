use super::*;
use crate::markdown::inline::run::Role;

fn star(length: usize, around: [Option<char>; 2]) -> Run {
    Run::new('*', length, around, false)
}

#[test]
fn keeps_a_closer_without_an_opener() {
    let mut runs = [star(1, [Some('a'), None])];

    let paired = pair(&mut runs, true);

    assert_eq!(runs[0].roles, [Role::Literal]);
    assert_eq!(paired, Paired::default());
}

#[test]
fn strikes_between_two_pairs_of_tildes() {
    let mut runs = [
        Run::new(TILDE, 2, [None, Some('a')], false),
        Run::new(TILDE, 2, [Some('a'), None], false),
    ];

    pair(&mut runs, false);

    assert_eq!(runs[0].roles, [Role::Opens(Stress::Strike), Role::Hidden]);
    assert_eq!(runs[1].roles, [Role::Closes(Stress::Strike), Role::Hidden]);
}

#[test]
fn opens_till_the_end_only_while_more_may_come() {
    let mut open = [star(2, [None, Some('a')])];
    let mut closed = open.clone();

    let paired = pair(&mut open, true);
    let settled = pair(&mut closed, false);

    assert_eq!(open[0].roles, [Role::Opens(Stress::Strong), Role::Hidden]);
    assert!(paired.optimistic && !paired.withheld);
    assert_eq!(closed[0].roles, [Role::Literal, Role::Literal]);
    assert!(!settled.optimistic);
}

#[test]
fn strikes_till_the_end_only_while_more_may_come() {
    let mut runs = [Run::new(TILDE, 2, [None, Some('a')], false)];

    pair(&mut runs, true);

    assert_eq!(runs[0].roles, [Role::Opens(Stress::Strike), Role::Hidden]);
}

#[test]
fn withholds_a_run_at_the_end_that_closes_nothing() {
    let mut runs = [Run::new('*', 1, [Some(' '), None], true)];

    let paired = pair(&mut runs, true);

    assert_eq!(runs[0].roles, [Role::Withheld]);
    assert!(paired.withheld && !paired.optimistic);
}

#[test]
fn withholds_nothing_of_a_run_at_the_end_once_it_closes() {
    let mut runs = [
        star(1, [None, Some('a')]),
        Run::new('*', 1, [Some('a'), None], true),
    ];

    let paired = pair(&mut runs, true);

    assert_eq!(runs[1].roles, [Role::Closes(Stress::Emphasis)]);
    assert_eq!(paired, Paired::default());
}

#[test]
fn withholds_what_a_closer_at_the_end_leaves() {
    let mut runs = [
        star(1, [None, Some('a')]),
        Run::new('*', 2, [Some('a'), None], true),
    ];

    let paired = pair(&mut runs, true);

    assert_eq!(
        runs[1].roles,
        [Role::Closes(Stress::Emphasis), Role::Withheld]
    );
    assert!(paired.withheld);
}

#[test]
fn pairs_the_nearest_opener_first() {
    let mut runs = [
        star(2, [None, Some('a')]),
        star(1, [Some(' '), Some('b')]),
        star(1, [Some('b'), Some(' ')]),
        star(2, [Some('c'), None]),
    ];

    pair(&mut runs, false);

    assert_eq!(runs[1].roles, [Role::Opens(Stress::Emphasis)]);
    assert_eq!(runs[2].roles, [Role::Closes(Stress::Emphasis)]);
    assert_eq!(runs[0].roles, [Role::Opens(Stress::Strong), Role::Hidden]);
    assert_eq!(runs[3].roles, [Role::Closes(Stress::Strong), Role::Hidden]);
}

#[test]
fn pairs_what_is_left_of_a_long_run() {
    let mut runs = [star(3, [None, Some('a')]), star(3, [Some('a'), None])];

    pair(&mut runs, false);

    assert_eq!(
        runs[0].roles,
        [
            Role::Opens(Stress::Emphasis),
            Role::Opens(Stress::Strong),
            Role::Hidden
        ]
    );
    assert_eq!(
        runs[1].roles,
        [
            Role::Closes(Stress::Strong),
            Role::Hidden,
            Role::Closes(Stress::Emphasis)
        ]
    );
}

#[test]
fn drops_the_openers_between_a_pair() {
    let mut runs = [
        star(1, [None, Some('a')]),
        Run::new('_', 1, [Some(' '), Some('b')], false),
        star(1, [Some('b'), None]),
        Run::new('_', 1, [Some('c'), None], false),
    ];

    pair(&mut runs, false);

    assert_eq!(runs[1].roles, [Role::Literal]);
    assert_eq!(runs[3].roles, [Role::Literal]);
}
