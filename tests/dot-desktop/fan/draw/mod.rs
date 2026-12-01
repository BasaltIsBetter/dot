use std::time::{Duration, Instant};

use dot_api::{Effort, Model};
use winit::dpi::PhysicalSize;

use super::*;
use crate::app::tests::IdTranslator;
use crate::fan::Opening;

pub(super) const ROOM: PhysicalSize<u32> = PhysicalSize::new(2_000, 1_200);
pub(super) const ORIGIN: [f32; 2] = [1_000.0, 600.0];

pub(super) fn layout() -> Layout {
    Layout::reflowed(ROOM, 1.0)
}

pub(super) fn fan_at(now: Instant, clearing: Option<dot_api::Text>) -> Fan {
    Fan::open(
        Opening {
            at: ORIGIN,
            room: [2_000.0, 1_200.0],
            scale: 1.0,
            model: Model::OPUS_5_5,
            effort: Effort::High,
            clearing,
        },
        now,
    )
}

pub(super) fn drawn(fan: &Fan, now: Instant) -> Drawn {
    let layout = layout();
    let look = Look {
        translator: &IdTranslator,
        layout: &layout,
        exchanges: 3,
    };
    fan.draw(&look, now)
}

pub(super) fn texts(drawn: &Drawn) -> Vec<String> {
    drawn
        .overlay
        .iter()
        .flat_map(|pane| &pane.lines)
        .map(|placed| {
            placed
                .line
                .spans
                .iter()
                .map(|span| span.text.as_str())
                .collect()
        })
        .collect()
}

#[test]
fn the_wheel_fades_in_over_120_milliseconds() {
    let now = Instant::now();
    let fan = fan_at(now, None);

    let opening = drawn(&fan, now);
    let halfway = drawn(&fan, now + Duration::from_millis(60));
    let shown = drawn(&fan, now + Duration::from_millis(120));

    assert!(opening.figures.iter().all(|figure| figure.color.alpha == 0));
    assert!(
        opening
            .overlay
            .iter()
            .all(|pane| pane.lines[0].line.alpha == 0)
    );
    let backdrop = |drawn: &Drawn| drawn.figures[0].color.alpha;
    assert!(backdrop(&halfway) > 150 && backdrop(&halfway) < 230);
    assert_eq!(backdrop(&shown), 230);
    assert!(
        shown
            .overlay
            .iter()
            .all(|pane| pane.lines[0].line.alpha == OPAQUE)
    );
}

#[test]
fn the_content_behind_recedes_to_30_percent() {
    let now = Instant::now();

    assert_eq!(drawn(&fan_at(now, None), now).content, opacity(0.3));
}

#[test]
fn eases_out_and_holds_at_both_ends() {
    assert!(ease_out(-1.0).abs() < f64::EPSILON);
    assert!((ease_out(0.5) - 0.875).abs() < f64::EPSILON);
    assert!((ease_out(2.0) - 1.0).abs() < f64::EPSILON);
}

#[test]
fn a_readout_never_leaves_the_window() {
    let layout = layout();
    let mut pen = Pen {
        layout: &layout,
        scale: 1.0,
        shown: 1.0,
        drawn: Drawn::default(),
    };

    pen.readout([1_990.0, 100.0], vec![plain("abcd")]);

    let Outline::Plate { left, right, .. } = pen.drawn.figures[0].outline else {
        panic!("a readout sits on a plate");
    };
    assert!(right <= 2_000.0 - 14.0 + 0.5, "{right}");
    assert_eq!(pen.drawn.overlay[0].left, (left + 3.0).round());
}

#[test]
fn an_empty_readout_draws_nothing() {
    let layout = layout();
    let mut pen = Pen {
        layout: &layout,
        scale: 1.0,
        shown: 1.0,
        drawn: Drawn::default(),
    };

    pen.readout([10.0, 10.0], Vec::new());

    assert_eq!(pen.drawn, Drawn::default());
}

#[test]
fn text_is_placed_by_its_anchor_and_centred_on_its_point() {
    let layout = layout();
    let mut pen = Pen {
        layout: &layout,
        scale: 1.0,
        shown: 1.0,
        drawn: Drawn::default(),
    };
    let width = 4.0 * layout.advance_of(TextSize::Small);
    let height = layout.line_height_of(TextSize::Small);

    for anchor in [Anchor::Start, Anchor::Middle, Anchor::End] {
        pen.write([500.0, 300.0], anchor, vec![plain("abcd")]);
    }

    let lefts: Vec<f32> = pen.drawn.overlay.iter().map(|pane| pane.left).collect();
    assert_eq!(
        lefts,
        [
            500.0,
            (500.0 - width / 2.0).round(),
            (500.0 - width).round()
        ]
    );
    let top = pen.drawn.overlay[0].lines[0].top;
    assert_eq!(top, (300.0 - height / 2.0).round());
}
