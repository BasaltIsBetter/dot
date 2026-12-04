use super::*;

pub(super) const RETINA: f64 = 2.0;
pub(super) const WINDOW: PhysicalSize<u32> = PhysicalSize::new(2880, 1800);
const COLUMN_WIDTH: f32 = 64.0 * 20.8 * 0.6;

pub(super) fn layout() -> Layout {
    Layout::zoomed(WINDOW, RETINA)
}

pub(super) fn close(left: f32, right: f32) -> bool {
    (left - right).abs() < 0.01
}

#[test]
fn sizes_the_text_at_eight_tenths_of_13_on_20_points_on_a_retina_screen() {
    assert!(close(layout().font_size(), 20.8));
    assert!(close(layout().line_height(), 32.0));
}

#[test]
fn centres_the_column_across_the_window() {
    let layout = layout();
    let left_margin = layout.x(0);
    let right_margin = 2880.0 - layout.x(Layout::GRID_COLUMNS);

    assert!(close(
        left_margin,
        ((2880.0 - COLUMN_WIDTH) / 2.0_f32).floor()
    ));
    assert!((left_margin - right_margin).abs() <= 2.0);
}

#[test]
fn centres_the_main_rows_down_the_window() {
    let main_height = 8.0 * 32.0;

    assert!(close(
        layout().line_top(0),
        ((1800.0 - main_height) / 2.0_f32).floor()
    ));
}

#[test]
fn places_columns_and_lines_on_the_grid() {
    let layout = layout();

    assert!(close(layout.x(3) - layout.x(2), 12.48));
    assert!(close(layout.line_top(3) - layout.line_top(2), 32.0));
}

#[test]
fn shrinks_everything_to_fit_a_narrow_window() {
    let narrow = Layout::zoomed(PhysicalSize::new(800, 1800), RETINA);

    let width = narrow.x(Layout::GRID_COLUMNS) - narrow.x(0);

    assert!(narrow.font_size() < 20.8);
    assert!(close(width, 800.0 - 2.0 * 38.4));
    assert!(close(narrow.x(0), 38.4_f32.floor()));
}

#[test]
fn shrinks_everything_to_fit_a_short_window() {
    let short = Layout::zoomed(PhysicalSize::new(2880, 500), RETINA);

    let below_centre = 14.0 * short.line_height();

    assert!(short.font_size() < 20.8);
    assert!(close(below_centre, 500.0 - 2.0 * 38.4));
    assert!(short.line_top(Layout::ROWS) <= 500.0);
}

#[test]
fn never_shrinks_below_half_size() {
    let tiny = Layout::zoomed(PhysicalSize::new(100, 50), RETINA);

    assert!(close(tiny.font_size(), 10.4));
    assert!(close(tiny.x(0), 0.0));
    assert!(close(tiny.line_top(0), 0.0));
}

#[test]
fn keeps_full_size_in_a_large_window() {
    let large = Layout::zoomed(PhysicalSize::new(5120, 2880), RETINA);

    assert!(close(large.font_size(), 20.8));
}

#[test]
fn a_zoomed_grid_always_has_sixty_four_columns() {
    assert_eq!(layout().columns(), Layout::GRID_COLUMNS);
    assert_eq!(
        Layout::zoomed(PhysicalSize::new(100, 50), RETINA).columns(),
        Layout::GRID_COLUMNS
    );
}

#[test]
fn a_reflowed_column_leans_left_of_the_centre_beside_the_sessions_column() {
    let wide = Layout::reflowed(WINDOW, RETINA);
    let width = 96.0 * 12.48;
    let free = 2880.0 - width;
    let shift = free * 200.0 / 640.0 - free / 2.0;

    assert_eq!(wide.room(), Room::Railed);
    assert_eq!(wide.columns(), Layout::WIDEST_COLUMN);
    assert!(close(wide.x(0), ((free / 2.0_f32).floor() + shift).floor()));
    assert!(close(wide.x(96) - wide.x(0), width));
}

#[test]
fn a_reflowed_column_is_centred_in_a_wide_window_without_sessions_column() {
    let wide = Layout::reflowed(PhysicalSize::new(1_600, 1_400), RETINA);
    let width = f32::from(wide.columns()) * 12.48;

    assert_eq!(wide.room(), Room::Wide);
    assert!(close(wide.x(0), ((1_600.0 - width) / 2.0_f32).floor()));
}

#[test]
fn a_reflowed_column_keeps_the_text_full_size_on_its_teleprompter_rows() {
    let narrow = Layout::reflowed(PhysicalSize::new(1100, 800), RETINA);

    assert!(close(narrow.font_size(), 20.8));
    assert!(close(narrow.line_height(), 35.2));
    assert!(close(layout().line_height(), 32.0));
}

#[test]
fn the_smallest_window_writes_compact_on_shorter_rows() {
    let smallest = Layout::reflowed(PhysicalSize::new(960, 640), RETINA);

    assert!(smallest.is_compact());
    assert!(close(smallest.font_size(), 19.2));
    assert!(close(smallest.line_height(), 28.8));
}

#[test]
fn a_reflowed_column_narrows_to_the_window_minus_its_margins() {
    let narrow = Layout::reflowed(PhysicalSize::new(1100, 800), RETINA);

    assert_eq!(narrow.room(), Room::Narrow);
    assert_eq!(narrow.columns(), 75);
    assert!(narrow.x(0) >= 76.8);
    assert!(narrow.x(narrow.columns()) <= 1100.0 - 76.8);
    assert!(narrow.x(narrow.columns() + 1) > 1100.0 - 76.8);
}

#[test]
fn a_reflowed_column_never_narrows_below_twenty_four_columns() {
    let tiny = Layout::reflowed(PhysicalSize::new(100, 50), RETINA);
    let empty = Layout::reflowed(PhysicalSize::new(0, 0), 1.0);

    assert_eq!(tiny.columns(), Layout::NARROWEST_COLUMN);
    assert_eq!(empty.columns(), Layout::NARROWEST_COLUMN);
    assert!(close(tiny.x(0), 0.0));
}

#[test]
fn finds_the_line_under_the_pointer() {
    let layout = layout();
    let x = f64::from(layout.x(0)) + 10.0;
    let inside_line_three = f64::from(layout.line_top(3)) + 1.0;
    let just_above_line_three = f64::from(layout.line_top(3)) - 1.0;

    assert_eq!(
        layout.line_at(PhysicalPosition::new(x, inside_line_three)),
        Some(3)
    );
    assert_eq!(
        layout.line_at(PhysicalPosition::new(x, just_above_line_three)),
        Some(2)
    );
}

#[test]
fn finds_no_line_beside_or_below_the_column() {
    let layout = layout();
    let y = f64::from(layout.line_top(3)) + 1.0;
    let left = f64::from(layout.x(0));
    let right = f64::from(layout.x(Layout::GRID_COLUMNS));

    assert_eq!(layout.line_at(PhysicalPosition::new(left - 1.0, y)), None);
    assert_eq!(layout.line_at(PhysicalPosition::new(left, y)), Some(3));
    assert_eq!(
        layout.line_at(PhysicalPosition::new(right - 1.0, y)),
        Some(3)
    );
    assert_eq!(layout.line_at(PhysicalPosition::new(right + 0.5, y)), None);
    assert_eq!(
        layout.line_at(PhysicalPosition::new(
            left,
            f64::from(layout.line_top(Layout::ROWS)) + 0.5
        )),
        None
    );
}

#[test]
fn gives_a_pointer_on_a_boundary_to_the_line_below() {
    let layout = layout();
    let x = f64::from(layout.x(1));

    let boundary = f64::from(layout.line_top(4));

    assert_eq!(layout.line_at(PhysicalPosition::new(x, boundary)), Some(4));
}

#[test]
fn scales_points_to_whole_pixels() {
    assert!(close(layout().scaled(12.0), 19.0));
    assert!(close(
        Layout::zoomed(PhysicalSize::new(800, 1800), RETINA).scaled(12.0),
        17.0
    ));
}

#[test]
fn never_widens_the_column_past_the_width_chosen() {
    let narrow = Layout::fitted(
        WINDOW,
        RETINA,
        Fit {
            widest: 64,
            ..Fit::default()
        },
    );
    let wider_than_dot = Layout::fitted(
        WINDOW,
        RETINA,
        Fit {
            widest: 200,
            ..Fit::default()
        },
    );
    let thinner_than_dot = Layout::fitted(
        WINDOW,
        RETINA,
        Fit {
            widest: 10,
            ..Fit::default()
        },
    );

    assert_eq!(narrow.columns(), 64);
    assert_eq!(wider_than_dot.columns(), Layout::WIDEST_COLUMN);
    assert_eq!(thinner_than_dot.columns(), Layout::NARROWEST_COLUMN);
    assert_eq!(
        Layout::reflowed(WINDOW, RETINA).columns(),
        Layout::fitted(WINDOW, RETINA, Fit::default()).columns()
    );
}

#[test]
fn leaves_out_the_sessions_column_when_the_user_says_never() {
    let railed = Layout::fitted(WINDOW, RETINA, Fit::default());
    let never = Layout::fitted(
        WINDOW,
        RETINA,
        Fit {
            rail: false,
            ..Fit::default()
        },
    );

    assert!(railed.room().has_rail());
    assert!(!never.room().has_rail());
    assert!(never.room().has_gutter());
}

#[test]
fn sets_the_reading_line_at_its_share_of_the_window() {
    let at = |reading| {
        Layout::fitted(
            WINDOW,
            RETINA,
            Fit {
                reading,
                ..Fit::default()
            },
        )
        .reading_line()
    };

    assert!(close(at(0.5), 900.0));
    assert!(close(at(1.0 / 3.0), 600.0));
    assert!(close(at(2.0), 1_800.0));
    assert!(close(at(-1.0), 0.0));
    assert!(close(layout().reading_line(), 900.0));
}

#[test]
fn draws_everything_larger_as_the_size_grows() {
    let window = PhysicalSize::new(2880, 1800);
    let at = |percent| {
        Layout::fitted(
            window,
            RETINA,
            Fit {
                size: percent,
                ..Fit::default()
            },
        )
    };

    assert_eq!(at(Fit::FORMER_SIZE), Layout::reflowed(window, RETINA));
    assert!((at(1.0).scale() - 2.0).abs() < f32::EPSILON);
    assert!((at(1.3).scale() - 2.6).abs() < 1e-5);
    assert!(at(1.3).font_size() > at(1.0).font_size());
    assert!(at(1.0).font_size() > at(0.8).font_size());
}

#[test]
fn keeps_the_size_within_half_and_twice_the_screen_points() {
    let window = PhysicalSize::new(2880, 1800);
    let at = |share| Layout::zoomed_to(window, RETINA, share).scale();

    assert!((at(0.1) - 1.0).abs() < f32::EPSILON);
    assert!((at(9.0) - 4.0).abs() < f32::EPSILON);
    assert!((at(Fit::FORMER_SIZE) - Layout::zoomed(window, RETINA).scale()).abs() < f32::EPSILON);
}

#[test]
fn turns_each_size_into_its_share_of_the_screen_points() {
    let shares: Vec<f32> = dot_api::InterfaceSize::ALL
        .into_iter()
        .map(Fit::size_of)
        .collect();

    let expected = [0.8, 0.9, 1.0, 1.15, 1.3];
    assert_eq!(shares.len(), expected.len());
    for (share, expected) in shares.iter().zip(expected) {
        assert!((share - expected).abs() < 1e-6, "{share} {expected}");
    }
}

fn fitted(width: u32, height: u32) -> Layout {
    let fit = Fit {
        size: 1.0,
        reading: 0.3,
        ..Fit::default()
    };
    Layout::fitted(PhysicalSize::new(width, height), 1.0, fit)
}

#[test]
fn a_compact_window_writes_smaller_on_shorter_rows_and_reads_two_thirds_down() {
    let compact = fitted(600, 400);
    let full = fitted(1_000, 700);

    assert!(compact.is_compact());
    assert!(close(compact.font_size(), 12.0));
    assert!(close(compact.advance(), 7.2));
    assert!(close(compact.line_height(), 18.0));
    assert!(close(compact.reading_line(), 272.0));
    assert!(compact.x(0) >= 14.0 && compact.x(0) < 14.0 + compact.advance());
    assert!(!full.is_compact());
    assert!(close(full.font_size(), 13.0));
    assert!(close(full.line_height(), 22.0));
    assert!(close(full.reading_line(), 210.0));
}

#[test]
fn a_compact_window_has_a_lower_bar_without_its_middle_and_a_shorter_gauge() {
    let compact = fitted(1_200, 400);
    let full = fitted(1_200, 800);

    assert!(close(compact.strip_top(), 376.0));
    assert!(!compact.has_room_for_the_middle_zone());
    assert_eq!(compact.gauge_size(), [28.0, 4.0]);
    assert!(close(full.strip_top(), 772.0));
    assert!(full.has_room_for_the_middle_zone());
    assert_eq!(full.gauge_size(), [50.0, 5.0]);
}

#[test]
fn the_ribbon_shows_where_the_rail_has_no_room() {
    assert!(fitted(1_000, 700).has_ribbon());
    assert!(!fitted(1_200, 700).has_ribbon());
    assert!(fitted(1_200, 400).has_ribbon());
}
