use proptest::prelude::*;

use super::*;

const AREA: Area = Area {
    left: 10.0,
    top: 20.0,
    width: 600.0,
    height: 400.0,
};

fn surface(area: Area) -> f64 {
    f64::from(area.width) * f64::from(area.height)
}

#[test]
fn fills_the_area_in_proportion_to_the_values() {
    let placed = squarify(&[6.0, 2.0, 2.0, 1.0, 1.0], AREA);

    assert_eq!(
        placed.iter().map(|&(index, _)| index).collect::<Vec<_>>(),
        [0, 1, 2, 3, 4]
    );
    let total: f64 = placed.iter().map(|&(_, area)| surface(area)).sum();
    assert!((total - surface(AREA)).abs() < 1.0);
    let first = surface(placed[0].1);
    assert!((first / surface(AREA) - 0.5).abs() < 0.001);
}

#[test]
fn skips_what_is_worth_nothing() {
    let placed = squarify(&[0.0, 3.0, -1.0, f64::NAN, f64::INFINITY, 1.0], AREA);

    assert_eq!(
        placed.iter().map(|&(index, _)| index).collect::<Vec<_>>(),
        [1, 5]
    );
}

#[test]
fn places_nothing_without_values_or_room() {
    assert_eq!(squarify(&[], AREA), Vec::new());
    assert_eq!(squarify(&[0.0], AREA), Vec::new());
    assert_eq!(squarify(&[1.0], Area { width: 0.0, ..AREA }), Vec::new());
}

#[test]
fn keeps_rectangles_close_to_squares() {
    let placed = squarify(
        &[1.0; 4],
        Area {
            left: 0.0,
            top: 0.0,
            width: 200.0,
            height: 200.0,
        },
    );

    for (_, area) in placed {
        assert!((area.width - 100.0).abs() < 0.01 && (area.height - 100.0).abs() < 0.01);
    }
}

#[test]
fn holds_its_edges_and_tells_its_far_sides() {
    assert!(AREA.holds([10.0, 20.0]));
    assert!(AREA.holds([610.0, 420.0]));
    assert!(!AREA.holds([9.9, 30.0]));
    assert!(!AREA.holds([30.0, 420.1]));
    assert!((AREA.right() - 610.0).abs() < f32::EPSILON);
    assert!((AREA.bottom() - 420.0).abs() < f32::EPSILON);
}

proptest! {
    #[test]
    fn covers_the_area_without_overlap(values in prop::collection::vec(0.1_f64..100.0, 1..12)) {
        let placed = squarify(&values, AREA);

        prop_assert_eq!(placed.len(), values.len());
        let total: f64 = placed.iter().map(|&(_, area)| surface(area)).sum();
        prop_assert!((total - surface(AREA)).abs() < surface(AREA) * 1e-4);
        for (first, (_, one)) in placed.iter().enumerate() {
            prop_assert!(one.left >= AREA.left - 0.01 && one.right() <= AREA.right() + 0.01);
            prop_assert!(one.top >= AREA.top - 0.01 && one.bottom() <= AREA.bottom() + 0.01);
            for (_, other) in &placed[first + 1..] {
                let across = one.right().min(other.right()) - one.left.max(other.left);
                let down = one.bottom().min(other.bottom()) - one.top.max(other.top);
                prop_assert!(across <= 0.01 || down <= 0.01);
            }
        }
    }
}

fn close(area: Area, [left, top, width, height]: [f32; 4]) -> bool {
    [
        (area.left, left),
        (area.top, top),
        (area.width, width),
        (area.height, height),
    ]
    .iter()
    .all(|(got, wanted)| (got - wanted).abs() < 1e-3)
}

#[test]
fn lays_rows_then_columns_as_the_room_left_turns() {
    let room = Area {
        left: 0.0,
        top: 0.0,
        width: 6.0,
        height: 4.0,
    };

    let placed = squarify(&[6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0], room);

    let wanted: [[f32; 4]; 7] = [
        [0.0, 0.0, 3.0, 2.0],
        [0.0, 2.0, 3.0, 2.0],
        [3.0, 0.0, 12.0 / 7.0, 7.0 / 3.0],
        [3.0 + 12.0 / 7.0, 0.0, 9.0 / 7.0, 7.0 / 3.0],
        [3.0, 7.0 / 3.0, 1.2, 5.0 / 3.0],
        [4.2, 7.0 / 3.0, 1.2, 5.0 / 3.0],
        [5.4, 7.0 / 3.0, 0.6, 5.0 / 3.0],
    ];
    assert_eq!(placed.len(), wanted.len());
    for ((index, area), (expected, rectangle)) in placed.iter().zip(wanted.iter().enumerate()) {
        assert_eq!(*index, expected);
        assert!(close(*area, *rectangle), "{index}: {area:?}");
    }
}
