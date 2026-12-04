use winit::dpi::PhysicalSize;

use super::*;
use crate::canvas::Fit;
use crate::skills::board::tests::layout;

#[test]
fn lays_the_map_left_and_the_list_right_like_the_prototype() {
    let frame = Frame::of(&layout());

    assert!((frame.whole.top - TOP).abs() < 0.01);
    assert!((frame.whole.bottom() - (900.0 - BOTTOM)).abs() < 0.01);
    assert!((frame.whole.right() - (1_440.0 - EDGE / 2.0 - LIST_WIDTH - LIST_GAP)).abs() < 0.01);
    assert!((frame.list[0] - (frame.whole.right() + LIST_GAP)).abs() < 0.01);
    assert!((frame.list[1] - (1_440.0 - EDGE / 2.0)).abs() < 0.01);
    assert!((frame.gauge.width - GAUGE).abs() < 0.01);
    assert!((frame.map.right() - (frame.gauge.left - GAUGE_GAP)).abs() < 0.01);
}

#[test]
fn a_narrow_window_keeps_a_map_and_a_list() {
    let narrow = Layout::fitted(PhysicalSize::new(500, 300), 1.0, Fit::default());

    let frame = Frame::of(&narrow);

    assert!(frame.whole.width >= frame.points(SMALLEST_MAP) - 0.01);
    assert!(frame.whole.height >= frame.points(SHORTEST_MAP) - 0.01);
    assert!(frame.list[1] - frame.list[0] >= frame.points(NARROWEST_LIST) - 0.01);
}

fn sized(width: u32, height: u32) -> Layout {
    Layout::fitted(
        PhysicalSize::new(width, height),
        1.0,
        Fit {
            size: 1.0,
            ..Fit::default()
        },
    )
}

#[test]
fn the_map_starts_at_its_edge_or_just_left_of_the_text_column() {
    for width in [1_440, 3_000] {
        let layout = sized(width, 900);

        let frame = Frame::of(&layout);

        let wanted = EDGE.max(layout.x(0) - SIDE);
        assert!((frame.whole.left - wanted).abs() < 0.01, "{width}");
    }
    let wide = sized(3_000, 900);
    assert!(wide.x(0) - SIDE > EDGE);
}

#[test]
fn a_tiny_window_keeps_the_shortest_map_and_fits_the_list_inside() {
    let frame = Frame::of(&sized(400, 200));

    assert!((frame.whole.bottom() - (TOP + SHORTEST_MAP)).abs() < 0.01);
    assert!((frame.whole.left - COMPACT_EDGE).abs() < 0.01);
    assert!(frame.list[1] - frame.list[0] >= NARROWEST_LIST);
    assert!(frame.list[1] <= 400.0);
}
