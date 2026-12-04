mod scale;
mod wheel;

use std::time::Instant;

use dot_api::Translator;
use dot_transcript::{Ink, Line, OPAQUE, Placed, Span, columns, opacity};

use crate::canvas::{Figure, Layout, Outline, Paint, Pane, TextSize};
use crate::fan::scale::float;
use crate::fan::{FADE, Fan};

const READOUT_OFFSET: f32 = 14.0;
const READOUT_PADDING: f32 = 3.0;
const READOUT_HEIGHT: f32 = 16.0;
const SEPARATOR: &str = " · ";
const READOUT_INK: Ink = Ink::Secondary;
const READOUT_FIGURE_INK: Ink = Ink::Full;
const STROKE: f32 = 1.0;

pub(crate) struct Look<'a, T> {
    pub(crate) translator: &'a T,
    pub(crate) layout: &'a Layout,
    pub(crate) exchanges: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Drawn {
    pub(crate) figures: Vec<Figure>,
    pub(crate) overlay: Vec<Pane>,
    pub(crate) content: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Anchor {
    Start,
    Middle,
    End,
}

struct Pen<'a> {
    layout: &'a Layout,
    scale: f32,
    shown: f64,
    drawn: Drawn,
}

impl Fan {
    pub(crate) fn draw(&self, look: &Look<'_, impl Translator>, now: Instant) -> Drawn {
        let opened = now.saturating_duration_since(self.opened_at);
        let mut pen = Pen {
            layout: look.layout,
            scale: self.scale,
            shown: ease_out(opened.as_secs_f64() / FADE.as_secs_f64()),
            drawn: Drawn {
                content: opacity(self.content_share(now)),
                ..Drawn::default()
            },
        };
        match self.menu {
            Some((scale, _)) => self.draw_scale(&mut pen, &scale, look.translator),
            None => self.draw_wheel(&mut pen, look),
        }
        pen.drawn
    }
}

impl Pen<'_> {
    fn points(&self, points: f32) -> f32 {
        points * self.scale
    }

    fn stroke(&self) -> f32 {
        self.points(STROKE)
    }

    fn figure(&mut self, outline: Outline, paint: Paint) {
        let figure = Figure::new(outline, paint).faded(opacity(self.shown));
        self.drawn.figures.push(figure);
    }

    fn width_of(&self, spans: &[Span]) -> f32 {
        let characters: usize = spans.iter().map(|span| columns(&span.text)).sum();
        float(characters) * self.layout.advance_of(TextSize::Small)
    }

    fn write(&mut self, [x, middle]: [f32; 2], anchor: Anchor, spans: Vec<Span>) {
        let width = self.width_of(&spans);
        let left = match anchor {
            Anchor::Start => x,
            Anchor::Middle => x - width / 2.0,
            Anchor::End => x - width,
        };
        let height = self.layout.line_height_of(TextSize::Small);
        self.drawn.overlay.push(Pane {
            left: left.round(),
            size: TextSize::Small,
            top: 0.0,
            bottom: self.layout.height(),
            lines: vec![Placed {
                top: (middle - height / 2.0).round(),
                line: Line::new(0, spans).faded(self.shown),
                clip: None,
            }],
        });
    }

    fn readout(&mut self, [left, top]: [f32; 2], spans: Vec<Span>) {
        if spans.is_empty() {
            return;
        }
        let width = self.width_of(&spans) + 2.0 * self.points(READOUT_PADDING);
        let rightmost = self.layout.width() - width - self.points(READOUT_OFFSET);
        let left = left.min(rightmost);
        let middle = top.round() + self.points(READOUT_HEIGHT) / 2.0;
        self.write_on_a_plate([left, middle], Anchor::Start, spans);
    }

    fn write_on_a_plate(&mut self, [x, middle]: [f32; 2], anchor: Anchor, spans: Vec<Span>) {
        let padding = self.points(READOUT_PADDING);
        let width = self.width_of(&spans) + 2.0 * padding;
        let left = match anchor {
            Anchor::Start => x,
            Anchor::Middle => x - width / 2.0,
            Anchor::End => x - width,
        }
        .round();
        let height = self.points(READOUT_HEIGHT);
        let top = (middle - height / 2.0).round();
        let plate = Outline::Plate {
            left,
            top,
            right: left + width,
            bottom: top + height,
        };
        self.figure(plate, Paint::veil(OPAQUE));
        self.write([left + padding, top + height / 2.0], Anchor::Start, spans);
    }
}

fn plain(text: impl Into<String>) -> Span {
    Span::new(text, READOUT_INK)
}

fn figure(text: impl Into<String>) -> Span {
    Span::new(text, READOUT_FIGURE_INK)
}

fn ease_out(progress: f64) -> f64 {
    1.0 - (1.0 - progress.clamp(0.0, 1.0)).powi(3)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/fan/draw/mod.rs"]
mod tests;
