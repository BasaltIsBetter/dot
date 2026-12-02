use super::*;

#[test]
fn both_stars_fill_the_icon_box_and_mirror_themselves() {
    for star in [FILLED, HOLLOW] {
        for row in star {
            assert_eq!(row.len(), 9);
            assert_eq!(row.chars().rev().collect::<String>(), row);
        }
    }
}

#[test]
fn the_hollow_star_has_fewer_dots_than_the_filled_one() {
    let dots = |star: Dots| {
        star.iter()
            .map(|row| row.matches('#').count())
            .sum::<usize>()
    };

    assert!(dots(HOLLOW) < dots(FILLED));
}
