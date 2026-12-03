use crate::canvas::layout::Layout;
use crate::canvas::mark::{Paint, Rectangle};
use crate::canvas::scene::Pane;
use dot_transcript::{Ink, Placed, Span};

const GROUND: Ink = Ink::Ground;
const GROUND_REACH: f32 = 0.2;
const GROUND_INSET: f32 = 0.25;
const STRIKE_RISE: f32 = 0.08;
const STRIKE: f32 = Layout::HAIRLINE;
const UNDERLINE_DROP: f32 = 0.42;
const UNDERLINE_WEIGHT: f32 = 1.0;
const HALF: f32 = 0.5;

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Decorations {
    pub(crate) grounds: Vec<Rectangle>,
    pub(crate) strokes: Vec<Rectangle>,
}

pub(crate) fn decorations(panes: &[Pane], layout: &Layout) -> Decorations {
    let mut decorations = Decorations::default();
    for pane in panes {
        for placed in &pane.lines {
            decorate(placed, pane, layout, &mut decorations);
        }
    }
    decorations
}

fn decorate(placed: &Placed, pane: &Pane, layout: &Layout, decorations: &mut Decorations) {
    let spans = &placed.line.spans;
    if !spans
        .iter()
        .any(|span| span.style.ground || span.style.struck || span.style.underlined)
    {
        return;
    }
    let advance = layout.advance_of(pane.size);
    let height = layout.line_height_of(pane.size);
    let font_size = layout.font_size_of(pane.size);
    let clip = placed
        .clip
        .map_or([pane.top, pane.bottom], |[top, bottom]| {
            [top.max(pane.top), bottom.min(pane.bottom)]
        });
    let alpha = placed.line.alpha;
    let x = |column: u16| (pane.left + f32::from(column) * advance).round();
    let mut column = placed.line.indent;
    for span in spans.iter().filter(|span| !span.text.is_empty()) {
        let end = column.saturating_add(columns_of(span));
        let [left, right] = [x(column), x(end)];
        if span.style.ground {
            let reach = (GROUND_REACH * advance).round();
            let inset = (height - font_size) * GROUND_INSET;
            let top = (placed.top + inset).round();
            let bottom = (placed.top + height - inset).round();
            let ground = Rectangle {
                left: left - reach,
                top,
                width: right - left + 2.0 * reach,
                height: bottom - top,
                color: Paint::shaded(GROUND, 0, alpha),
            };
            push_clipped(&mut decorations.grounds, ground, clip);
        }
        if span.style.struck {
            let stroke = Rectangle {
                left,
                top: (placed.top + height * HALF - STRIKE_RISE * font_size).round(),
                width: right - left,
                height: STRIKE,
                color: Paint::shaded(span.ink, span.heat, alpha),
            };
            push_clipped(&mut decorations.strokes, stroke, clip);
        }
        if span.style.underlined {
            let underline = Rectangle {
                left,
                top: (placed.top + height * HALF + UNDERLINE_DROP * font_size).round(),
                width: right - left,
                height: layout.scaled(UNDERLINE_WEIGHT).max(Layout::HAIRLINE),
                color: Paint::shaded(span.ink, span.heat, alpha),
            };
            push_clipped(&mut decorations.strokes, underline, clip);
        }
        column = end;
    }
}

fn columns_of(span: &Span) -> u16 {
    u16::try_from(span.columns()).unwrap_or(u16::MAX)
}

fn push_clipped(rectangles: &mut Vec<Rectangle>, mut rectangle: Rectangle, clip: [f32; 2]) {
    if rectangle.clip_to(clip) {
        rectangles.push(rectangle);
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/canvas/decoration.rs"]
mod tests;
