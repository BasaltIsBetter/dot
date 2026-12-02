use proptest::prelude::*;
use winit::dpi::PhysicalSize;

use super::*;
use crate::canvas::Fit;

fn layout() -> Layout {
    Layout::fitted(
        PhysicalSize::new(1_440, 900),
        1.0,
        Fit {
            size: 1.0,
            ..Fit::default()
        },
    )
}

fn columns(count: usize, size: TextSize) -> f32 {
    float(count) * layout().advance_of(size)
}

#[test]
fn a_short_name_holds_on_one_line_with_its_cost_beside() {
    let label = fitted(
        "simplify",
        "53",
        [columns(20, TextSize::Small), 200.0],
        &layout(),
    );

    assert_eq!(label.size, TextSize::Small);
    assert_eq!(label.lines, ["simplify"]);
    assert_eq!(label.amount, Amount::Beside);
    assert!((label.height - layout().line_height_of(TextSize::Small)).abs() < f32::EPSILON);
}

#[test]
fn a_long_name_breaks_after_its_dashes_with_its_cost_below() {
    let label = fitted(
        "m06-error-handling",
        "75",
        [columns(10, TextSize::Small), 200.0],
        &layout(),
    );

    assert_eq!(label.size, TextSize::Small);
    assert_eq!(label.lines, ["m06-error-", "handling"]);
    assert_eq!(label.amount, Amount::Below);
    assert!((label.height - 3.0 * layout().line_height_of(TextSize::Small)).abs() < 0.01);
}

#[test]
fn a_name_too_tall_for_the_tile_takes_the_smaller_size() {
    let tall = layout().line_height_of(TextSize::Small);
    let label = fitted(
        "m06-error-handling",
        "75",
        [columns(10, TextSize::Small), 2.0 * tall],
        &layout(),
    );

    assert_eq!(label.size, TextSize::Tiny);
}

#[test]
fn the_cost_goes_when_there_is_no_room_for_it() {
    let line = layout().line_height_of(TextSize::Tiny);
    let label = fitted(
        "abcdefghij",
        "1234",
        [columns(10, TextSize::Small), line],
        &layout(),
    );

    assert_eq!(label.amount, Amount::Hidden);
    assert_eq!(label.size, TextSize::Tiny);
    assert_eq!(label.lines.concat(), "abcdefghij");
}

#[test]
fn a_word_wider_than_the_tile_is_cut_in_the_last_resort() {
    let label = fitted(
        "abcdefghijklmnop",
        "1",
        [columns(4, TextSize::Tiny), 400.0],
        &layout(),
    );

    assert_eq!(label.size, TextSize::Small);
    assert!(label.lines.iter().all(|line| line.chars().count() <= 3));
    assert_eq!(label.lines.concat(), "abcdefghijklmnop");
}

#[test]
fn splits_into_pieces_after_each_dash_and_colon() {
    assert_eq!(pieces("figma:figma-use"), ["figma:", "figma-", "use"]);
    assert_eq!(pieces("plain"), ["plain"]);
    assert_eq!(pieces("end-"), ["end-"]);
}

proptest! {
    #[test]
    fn the_lines_always_give_the_name_back(name in "[a-z:-]{1,30}", width in 10.0_f32..300.0, height in 5.0_f32..300.0) {
        let label = fitted(&name, "12", [width, height], &layout());

        prop_assert_eq!(label.lines.concat(), name);
    }
}

#[test]
fn a_name_and_its_cost_that_fill_the_line_exactly_stay_side_by_side() {
    let label = fitted(
        "simplify",
        "531",
        [columns(13, TextSize::Small), 200.0],
        &layout(),
    );

    assert_eq!(label.amount, Amount::Beside);

    let below = fitted(
        "simplify",
        "5312",
        [columns(13, TextSize::Small), 200.0],
        &layout(),
    );
    assert_eq!((below.size, below.amount), (TextSize::Small, Amount::Below));
}

#[test]
fn a_label_exactly_as_tall_as_the_tile_fits_and_no_taller_one_does() {
    let line = layout().line_height_of(TextSize::Small);
    let fitting = fitted(
        "simplify",
        "53",
        [columns(20, TextSize::Small), line],
        &layout(),
    );
    let tiny = layout().line_height_of(TextSize::Tiny);
    let squeezed = fitted(
        "simplify",
        "53",
        [columns(20, TextSize::Small), tiny / 2.0],
        &layout(),
    );

    assert_eq!(
        (fitting.size, fitting.amount),
        (TextSize::Small, Amount::Beside)
    );
    assert!((fitting.height - line).abs() < f32::EPSILON);
    assert_eq!(
        (squeezed.size, squeezed.amount),
        (TextSize::Tiny, Amount::Hidden)
    );
}

#[test]
fn a_piece_too_wide_for_the_larger_size_takes_the_smaller_one() {
    let width = columns(5, TextSize::Small);
    assert!(width / layout().advance_of(TextSize::Tiny) >= 6.0);

    let label = fitted("abcdef", "1", [width, 400.0], &layout());

    assert_eq!(label.size, TextSize::Tiny);
    assert_eq!(label.lines, ["abcdef"]);
}
