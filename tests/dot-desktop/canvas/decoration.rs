use winit::dpi::PhysicalSize;

use super::*;
use crate::canvas::layout::TextSize;
use dot_transcript::{Face, Line, OPAQUE, Style};

const SIZE: PhysicalSize<u32> = PhysicalSize::new(2000, 1400);
const LEFT: f32 = 50.0;
const TOP: f32 = 100.0;
const CODE: Style = Style {
    face: Face::Regular,
    ground: true,
    struck: false,
    underlined: false,
    ruled: false,
};
const STRUCK: Style = Style {
    face: Face::Regular,
    ground: false,
    struck: true,
    underlined: false,
    ruled: false,
};

fn layout() -> Layout {
    Layout::reflowed(SIZE, 2.0)
}

fn pane(lines: Vec<Placed>) -> Pane {
    Pane {
        left: LEFT,
        size: TextSize::Regular,
        top: 0.0,
        bottom: 1_000.0,
        lines,
    }
}

fn placed(spans: Vec<Span>) -> Placed {
    Placed {
        top: TOP,
        line: Line::new(2, spans),
        clip: None,
    }
}

fn code_line() -> Placed {
    placed(vec![
        Span::new("ab ", Ink::Full),
        Span::new("code", Ink::Full).styled(CODE),
        Span::new(" x", Ink::Full),
    ])
}

fn expected_ground(layout: &Layout, alpha: u8) -> Rectangle {
    let advance = layout.advance_of(TextSize::Regular);
    let height = layout.line_height_of(TextSize::Regular);
    let font_size = layout.font_size_of(TextSize::Regular);
    let reach = (0.2 * advance).round();
    let inset = (height - font_size) * 0.25;
    let top = (TOP + inset).round();
    let bottom = (TOP + height - inset).round();
    let left = (LEFT + 5.0 * advance).round();
    let right = (LEFT + 9.0 * advance).round();
    Rectangle {
        left: left - reach,
        top,
        width: right - left + 2.0 * reach,
        height: bottom - top,
        color: Paint::shaded(Ink::Ground, 0, alpha),
    }
}

#[test]
fn draws_nothing_for_plain_text() {
    let line = placed(vec![Span::new("plain", Ink::Full)]);

    assert_eq!(
        decorations(&[pane(vec![line])], &layout()),
        Decorations::default()
    );
}

#[test]
fn grounds_code_from_its_first_column_to_its_last() {
    let layout = layout();

    let drawn = decorations(&[pane(vec![code_line()])], &layout);

    assert_eq!(drawn.grounds, vec![expected_ground(&layout, OPAQUE)]);
    assert_eq!(drawn.strokes, []);
}

#[test]
fn fades_a_ground_with_its_line() {
    let layout = layout();
    let mut line = code_line();
    line.line.alpha = 128;

    let drawn = decorations(&[pane(vec![line])], &layout);

    assert_eq!(drawn.grounds, vec![expected_ground(&layout, 128)]);
}

#[test]
fn strikes_through_the_middle_of_struck_text_in_its_colour() {
    let layout = layout();
    let advance = layout.advance_of(TextSize::Regular);
    let height = layout.line_height_of(TextSize::Regular);
    let font_size = layout.font_size_of(TextSize::Regular);
    let mut line = placed(vec![
        Span::new("a ", Ink::Full),
        Span::new("gone", Ink::Secondary).heated(40).styled(STRUCK),
    ]);
    line.line.alpha = 200;

    let drawn = decorations(&[pane(vec![line])], &layout);

    let left = (LEFT + 4.0 * advance).round();
    let right = (LEFT + 8.0 * advance).round();
    assert_eq!(
        drawn.strokes,
        vec![Rectangle {
            left,
            top: (TOP + height * 0.5 - 0.08 * font_size).round(),
            width: right - left,
            height: Layout::HAIRLINE,
            color: Paint::shaded(Ink::Secondary, 40, 200),
        }]
    );
    assert_eq!(drawn.grounds, []);
}

#[test]
fn clips_decorations_to_the_band_of_their_line() {
    let layout = layout();
    let whole = expected_ground(&layout, OPAQUE);
    let mut cut = code_line();
    cut.clip = Some([0.0, whole.top + 2.0]);
    let mut hidden = code_line();
    hidden.clip = Some([0.0, whole.top]);

    let drawn = decorations(&[pane(vec![cut, hidden])], &layout);

    assert_eq!(drawn.grounds.len(), 1);
    assert_eq!(drawn.grounds[0].top, whole.top);
    assert_eq!(drawn.grounds[0].height, 2.0);
}

#[test]
fn clips_decorations_to_their_pane() {
    let layout = layout();
    let whole = expected_ground(&layout, OPAQUE);
    let mut short = pane(vec![code_line()]);
    short.bottom = whole.top + 2.0;
    let mut below = pane(vec![code_line()]);
    below.top = TOP + 500.0;

    let drawn = decorations(&[short, below], &layout);

    assert_eq!(drawn.grounds.len(), 1);
    assert_eq!(drawn.grounds[0].height, 2.0);
}

#[test]
fn draws_nothing_for_an_empty_piece() {
    let line = placed(vec![
        Span::new("", Ink::Full).styled(CODE),
        Span::new("", Ink::Full).styled(STRUCK),
    ]);

    assert_eq!(
        decorations(&[pane(vec![line])], &layout()),
        Decorations::default()
    );
}

#[test]
fn reaches_past_the_code_by_a_share_of_the_advance_at_any_scale() {
    let layout = Layout::reflowed(SIZE, 1.0);

    let drawn = decorations(&[pane(vec![code_line()])], &layout);

    assert_eq!(drawn.grounds, vec![expected_ground(&layout, OPAQUE)]);
}
