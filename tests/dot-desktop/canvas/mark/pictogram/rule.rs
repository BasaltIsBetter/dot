use winit::dpi::PhysicalSize;

use super::*;
use dot_transcript::Ink;

const CELL: Cell = Cell {
    left: 100.0,
    right: 116.0,
    top: 200.0,
    bottom: 244.0,
};

fn layout() -> Layout {
    Layout::reflowed(PhysicalSize::new(2000, 1400), 2.0)
}

fn paint() -> Paint {
    Paint::ink(Ink::Receding)
}

fn drawn(character: char) -> Vec<Rectangle> {
    Arms::of(character)
        .expect("a box-drawing character")
        .drawn(CELL, &layout(), paint())
}

fn bounds(rectangles: &[Rectangle]) -> [f32; 4] {
    rectangles.iter().fold(
        [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
        |[left, top, right, bottom], rectangle| {
            [
                left.min(rectangle.left),
                top.min(rectangle.top),
                right.max(rectangle.left + rectangle.width),
                bottom.max(rectangle.top + rectangle.height),
            ]
        },
    )
}

#[test]
fn knows_the_box_drawing_characters_it_joins_and_no_other() {
    for character in "─│┌┐└┘├┤┬┴┼╭╮╰╯".chars() {
        assert!(Arms::of(character).is_some(), "{character}");
    }
    for character in "━║═┄|-+a ".chars() {
        assert!(Arms::of(character).is_none(), "{character}");
    }
}

#[test]
fn a_horizontal_rule_crosses_its_whole_cell_through_the_middle() {
    let rule = drawn('─');

    let [left, top, right, bottom] = bounds(&rule);
    assert_eq!([left, right], [CELL.left, CELL.right]);
    let weight = layout().scaled(1.0);
    assert_eq!(bottom - top, weight);
    assert!((top - (CELL.top + CELL.bottom - weight) / 2.0).abs() <= 0.5);
}

#[test]
fn a_vertical_rule_reaches_the_row_below_so_rows_join() {
    let rule = drawn('│');

    let [left, top, right, bottom] = bounds(&rule);
    assert_eq!(top, CELL.top);
    assert_eq!(bottom, CELL.bottom + 1.0);
    assert_eq!(right - left, layout().scaled(1.0));
    assert!((left - (CELL.left + CELL.right - (right - left)) / 2.0).abs() <= 0.5);
}

#[test]
fn a_cross_reaches_the_four_edges_of_its_cell() {
    assert_eq!(
        bounds(&drawn('┼')),
        [CELL.left, CELL.top, CELL.right, CELL.bottom + 1.0]
    );
    assert_eq!(
        bounds(&drawn('┌'))[0..2],
        [
            ((CELL.left + CELL.right - 2.0) / 2.0).round(),
            ((CELL.top + CELL.bottom - 2.0) / 2.0).round()
        ]
    );
}

#[test]
fn a_rounded_corner_bends_smoothly_and_stays_in_its_cell() {
    let corner = drawn('╭');

    let [left, top, right, bottom] = bounds(&corner);
    assert!(left >= CELL.left && right <= CELL.right);
    assert!(top >= CELL.top && bottom <= CELL.bottom + 1.0);
    assert_eq!(right, CELL.right);
    assert_eq!(bottom, CELL.bottom + 1.0);
    let smoothed = corner
        .iter()
        .filter(|rectangle| rectangle.color.dim < paint().dim)
        .count();
    assert!(smoothed > 0);
}

#[test]
fn each_rounded_corner_opens_toward_its_own_arms() {
    let middle = [
        f32::midpoint(CELL.left, CELL.right),
        f32::midpoint(CELL.top, CELL.bottom),
    ];
    for (character, [right, down]) in [
        ('╭', [true, true]),
        ('╮', [false, true]),
        ('╰', [true, false]),
        ('╯', [false, false]),
    ] {
        let [left, top, far_right, bottom] = bounds(&drawn(character));
        assert_eq!(far_right > middle[0] + 2.0, right, "{character}");
        assert_eq!(left < middle[0] - 2.0, !right, "{character}");
        assert_eq!(bottom > middle[1] + 2.0, down, "{character}");
        assert_eq!(top < middle[1] - 2.0, !down, "{character}");
    }
}
