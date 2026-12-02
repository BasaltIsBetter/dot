use super::*;
use crate::skills::board::tests::layout;
use crate::skills::stock::tests::read;

fn sprite() -> Sprite {
    read(&[("simplify", 1)]).catalog().unwrap().entries()[0].sprite
}

#[test]
fn a_sprite_needs_room_for_pixels_of_two_points() {
    let layout = layout();
    let mut pen = Pen::new(&layout, 1.0);

    draw_sprite_in(
        &mut pen,
        Some(sprite()),
        (15.9, [50.0, 50.0]),
        Paint::ink(Ink::Full),
    );
    assert_eq!(pen.marks, Vec::new());
    draw_sprite_in(&mut pen, None, (200.0, [50.0, 50.0]), Paint::ink(Ink::Full));
    assert_eq!(pen.marks, Vec::new());

    draw_sprite_in(
        &mut pen,
        Some(sprite()),
        (16.0, [50.0, 50.0]),
        Paint::ink(Ink::Full),
    );
    assert!(
        pen.marks
            .iter()
            .all(|mark| (mark.height - 2.0).abs() < f32::EPSILON)
    );
}

#[test]
fn a_sprite_takes_sixty_percent_of_its_room_up_to_six_point_pixels() {
    let layout = layout();
    let pixel_of = |space: f32| {
        let mut pen = Pen::new(&layout, 1.0);
        draw_sprite_in(
            &mut pen,
            Some(sprite()),
            (space, [100.0, 100.0]),
            Paint::ink(Ink::Full),
        );
        pen.marks[0].height
    };

    assert!((pixel_of(40.0) - 3.0).abs() < f32::EPSILON);
    assert!((pixel_of(1_000.0) - 6.0).abs() < f32::EPSILON);
}

#[test]
fn the_chip_holds_the_name_and_its_cost_beside_within_the_tile() {
    let layout = layout();
    let pen = Pen::new(&layout, 1.0);
    let tile = Area {
        left: 0.0,
        top: 0.0,
        width: 300.0,
        height: 200.0,
    };
    let label = fitted("simplify", "53", [278.0, 178.0], &layout);

    let chip = chip_area(&pen, (tile, 4.0), (&label, "53"));

    let characters = float("simplify".len() + "53".len() + AMOUNT_GAP.len());
    let expected = characters * layout.advance_of(label.size) + 2.0 * 5.0 + 2.0;
    assert!((chip.width - expected).abs() < 0.01);
    assert!((chip.left - 4.0).abs() < f32::EPSILON);
    assert!((chip.height - (label.height + 2.0)).abs() < 0.01);

    let narrow = Area {
        width: 20.0,
        ..tile
    };
    assert!((chip_area(&pen, (narrow, 4.0), (&label, "53")).width - 12.0).abs() < f32::EPSILON);
}
