use super::*;
use crate::skills::stock::tests::skill;

const COLUMN: Column = Column {
    top: 100.0,
    bottom: 700.0,
    scale: 1.0,
};

fn catalog() -> Catalog {
    Catalog::of(vec![
        skill("rust-router", 300),
        skill("rust-learner", 100),
        skill("m01-ownership", 200),
        skill("m02-resource", 50),
        skill("simplify", 70),
    ])
}

fn names(candidates: &[Candidate<'_>]) -> Vec<String> {
    candidates
        .iter()
        .map(|candidate| candidate.entry.name.clone())
        .collect()
}

#[test]
fn lists_what_is_not_loaded_by_section_then_name() {
    let catalog = catalog();
    let loaded = ["rust-router".to_owned()];
    let favorites = ["simplify".to_owned()];

    let listed = candidates(&catalog, (&loaded, &favorites), "");

    assert_eq!(
        names(&listed),
        ["simplify", "m01-ownership", "m02-resource", "rust-learner"]
    );
    assert_eq!(listed[0].section, Section::Favorites);
    assert_eq!(listed[1].section, Section::Family(0));
    assert_eq!(listed[3].section, Section::Family(1));
}

#[test]
fn a_search_lists_what_matches_best_first_and_marks_it() {
    let catalog = catalog();

    let listed = candidates(&catalog, (&[], &[]), "ro");

    assert_eq!(names(&listed), ["rust-router", "m02-resource"]);
    assert_eq!(listed[0].hits, [5, 6]);
}

#[test]
fn a_search_that_matches_nothing_lists_nothing() {
    assert_eq!(candidates(&catalog(), (&[], &[]), "zz"), Vec::new());
}

#[test]
fn every_row_is_one_square_high_whatever_its_tokens() {
    let catalog = catalog();
    let listed = candidates(&catalog, (&[], &[]), "");

    let (rows, _) = rows(&listed, (0, false), &COLUMN);

    assert_eq!(rows.len(), listed.len());
    assert!(rows.iter().all(|row| (row.height - SQUARE).abs() < 0.01));
    let doubled = Column {
        scale: 2.0,
        ..COLUMN
    };
    assert!((doubled.square() - 2.0 * SQUARE).abs() < 0.01);
}

#[test]
fn rows_open_a_section_each_time_it_changes() {
    let catalog = catalog();
    let favorites = ["simplify".to_owned()];
    let listed = candidates(&catalog, (&[], &favorites), "");

    let (rows, headers) = rows(&listed, (0, false), &COLUMN);

    assert_eq!(rows.len(), listed.len());
    assert_eq!(
        headers
            .iter()
            .map(|header| (header.section, header.count))
            .collect::<Vec<_>>(),
        [
            (Section::Favorites, 1),
            (Section::Family(0), 2),
            (Section::Family(1), 2)
        ]
    );
    assert!((headers[0].top - (COLUMN.top + LIST_HEAD)).abs() < 0.01);
    assert!((rows[0].top - (headers[0].top + SECTION)).abs() < 0.01);
    let after_first = rows[0].top + rows[0].height + ROW_GAP;
    assert!((headers[1].top - (after_first + SECTION_GAP)).abs() < 0.01);
}

#[test]
fn a_search_lists_its_rows_without_sections() {
    let catalog = catalog();
    let listed = candidates(&catalog, (&[], &[]), "simplify");

    let (rows, headers) = rows(&listed, (0, true), &COLUMN);

    assert_eq!(headers, Vec::new());
    assert!((rows[0].height - SQUARE).abs() < 0.01);
    assert!((rows[0].top - (COLUMN.top + LIST_HEAD)).abs() < 0.01);
}

#[test]
fn rows_stop_at_the_bottom_and_start_at_the_scroll() {
    let catalog = catalog();
    let listed = candidates(&catalog, (&[], &[]), "");
    let short = Column {
        bottom: COLUMN.top + LIST_HEAD + SECTION + 2.0 * SQUARE + ROW_GAP,
        ..COLUMN
    };

    let (rows, _) = rows(&listed, (0, false), &short);
    assert_eq!(rows.len(), 2);

    let (scrolled, headers) = rows_of(&listed, 3);
    assert_eq!(scrolled[0].item, 3);
    assert_eq!(headers[0].section, listed[3].section);
}

fn rows_of(listed: &[Candidate<'_>], scroll: usize) -> (Vec<Row>, Vec<Header>) {
    rows(listed, (scroll, false), &COLUMN)
}

#[test]
fn rows_and_headers_follow_the_scale() {
    let catalog = catalog();
    let favorites = ["simplify".to_owned()];
    let listed = candidates(&catalog, (&[], &favorites), "");
    let doubled = Column {
        scale: 2.0,
        bottom: 10_000.0,
        ..COLUMN
    };

    let (rows, headers) = rows(&listed, (0, false), &doubled);

    assert!((headers[0].top - (COLUMN.top + 2.0 * LIST_HEAD)).abs() < 0.01);
    assert!((rows[0].top - (headers[0].top + 2.0 * SECTION)).abs() < 0.01);
    assert!((rows[0].height - 2.0 * SQUARE).abs() < 0.01);
}

#[test]
fn a_row_that_ends_on_the_bottom_still_shows() {
    let catalog = catalog();
    let listed = candidates(&catalog, (&[], &[]), "");
    let (all, _) = rows_of(&listed, 0);
    let first_of_a_section = all
        .iter()
        .position(|row| listed[row.item].section != listed[all[0].item].section)
        .unwrap();
    let last = all[first_of_a_section];
    let ending = Column {
        bottom: last.top + last.height,
        ..COLUMN
    };
    let before = all[first_of_a_section - 1];
    let ending_before = Column {
        bottom: before.top + before.height + ROW_GAP + SECTION_GAP + SECTION,
        ..COLUMN
    };

    let (shown, _) = rows(&listed, (0, false), &ending);
    let (cut, _) = rows(&listed, (0, false), &ending_before);

    assert_eq!(shown.len(), first_of_a_section + 1);
    assert_eq!(cut.len(), first_of_a_section);
}

#[test]
fn a_favourite_wins_a_search_tie() {
    let catalog = Catalog::of(vec![skill("abc-x", 10), skill("abc-y", 10)]);
    let favorites = ["abc-y".to_owned()];

    let listed = candidates(&catalog, (&[], &favorites), "abc");

    assert_eq!(names(&listed), ["abc-y", "abc-x"]);
    let plain = candidates(&catalog, (&[], &[]), "abc");
    assert_eq!(names(&plain), ["abc-x", "abc-y"]);
}
