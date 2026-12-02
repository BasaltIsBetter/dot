use dot_transcript::Ink;

use super::*;
use crate::skills::board::tests::layout;
use crate::skills::stock::Sprite;

const AREA: Area = Area {
    left: 10.0,
    top: 20.0,
    width: 30.0,
    height: 12.0,
};

#[test]
fn rounds_rectangles_to_the_pixel_and_fades_them_as_the_page_opens() {
    let layout = layout();
    let mut pen = Pen::new(&layout, 0.5);

    pen.ground(
        Area {
            left: 1.4,
            top: 2.6,
            width: 3.5,
            height: -2.0,
        },
        Paint::ink(Ink::Full),
    );
    pen.mark(AREA, Paint::ink(Ink::Full));

    let ground = pen.grounds[0];
    assert_eq!(
        [ground.left, ground.top, ground.width, ground.height],
        [1.0, 3.0, 4.0, 0.0]
    );
    assert_eq!(
        pen.marks[0].color,
        Paint::ink(Ink::Full).dimmed(opacity(0.5))
    );
}

#[test]
fn an_outline_is_four_sides_inside_the_area() {
    let sides = sides(AREA, 2.0);

    assert_eq!(
        sides[0],
        Area {
            height: 2.0,
            ..AREA
        }
    );
    assert_eq!(
        sides[1],
        Area {
            top: 30.0,
            height: 2.0,
            ..AREA
        }
    );
    assert_eq!(sides[2], Area { width: 2.0, ..AREA });
    assert_eq!(
        sides[3],
        Area {
            left: 38.0,
            width: 2.0,
            ..AREA
        }
    );
}

#[test]
fn dashes_run_along_each_side_with_gaps_as_long_as_them() {
    let layout = layout();
    let mut pen = Pen::new(&layout, 1.0);

    pen.dashed(AREA, Paint::ink(Ink::Faint));

    let across = pen
        .marks
        .iter()
        .filter(|mark| (mark.height - 1.0).abs() < f32::EPSILON && mark.width > 1.0)
        .count();
    assert_eq!(across, 2 * 5);
    let total: f32 = pen.marks.iter().map(|mark| mark.width * mark.height).sum();
    assert!(total < 2.0 * (AREA.width + AREA.height));
}

#[test]
fn a_sprite_is_centred_and_drawn_run_by_run() {
    let layout = layout();
    let mut pen = Pen::new(&layout, 1.0);
    let sprite = crate::skills::stock::tests::read(&[("simplify", 1)])
        .catalog()
        .unwrap()
        .entries()[0]
        .sprite;

    pen.sprite(sprite, [100.0, 100.0], 2.0, Paint::ink(Ink::Full));

    assert_eq!(pen.marks.len(), sprite.runs().count());
    assert!(
        pen.marks
            .iter()
            .all(|mark| (84.0..=116.0).contains(&mark.left) && (84.0..=116.0).contains(&mark.top))
    );
    let mut empty = Pen::new(&layout, 1.0);
    empty.sprite(Sprite::default(), [0.0, 0.0], 2.0, Paint::ink(Ink::Full));
    assert_eq!(empty.marks, Vec::new());
}

#[test]
fn writes_a_line_centred_on_its_middle_and_says_how_wide_it_is() {
    let layout = layout();
    let mut pen = Pen::new(&layout, 1.0);

    let width = pen.write(
        [10.4, 50.0],
        TextSize::Small,
        vec![Span::new("abc", Ink::Full)],
    );
    let nothing = pen.write([0.0, 0.0], TextSize::Small, Vec::new());

    assert!((width - 3.0 * layout.advance_of(TextSize::Small)).abs() < 0.01);
    assert!(nothing.abs() < f32::EPSILON);
    assert_eq!(pen.panes.len(), 1);
    let pane = &pen.panes[0];
    assert!((pane.left - 10.0).abs() < f32::EPSILON);
    let height = layout.line_height_of(TextSize::Small);
    assert!((pane.lines[0].top - (50.0 - height / 2.0).round()).abs() < f32::EPSILON);
}

#[test]
fn truncates_with_an_ellipsis_only_when_needed() {
    assert_eq!(truncated("abcdef", 6), "abcdef");
    assert_eq!(truncated("abcdef", 4), "abc…");
    assert_eq!(truncated("abcdef", 0), "…");
}

#[test]
fn insets_without_ever_turning_inside_out() {
    assert_eq!(
        inset(AREA, 1.0),
        Area {
            left: 11.0,
            top: 21.0,
            width: 28.0,
            height: 10.0
        }
    );
    let gone = inset(AREA, 20.0);
    assert!(gone.width.abs() < f32::EPSILON && gone.height.abs() < f32::EPSILON);
}

#[test]
fn tints_a_colour_toward_the_black() {
    assert_eq!(tinted([200, 100, 0], 0.3).rgb(), [60, 30, 0]);
    assert_eq!(solid([200, 100, 0]).rgb(), [200, 100, 0]);
}
