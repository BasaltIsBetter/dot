use dot_transcript::{Ink, Line, OPAQUE, Placed, Span, columns, opacity};

use crate::canvas::{Layout, Paint, Pane, Rectangle, TextSize};
use crate::fan::float;
use crate::skills::board::Area;
use crate::skills::stock::{SPRITE_SIDE, Sprite};

const DASH: f32 = 3.0;

pub(super) struct Pen<'a> {
    pub(super) layout: &'a Layout,
    pub(super) shown: f64,
    pub(super) grounds: Vec<Rectangle>,
    pub(super) marks: Vec<Rectangle>,
    pub(super) panes: Vec<Pane>,
}

impl<'a> Pen<'a> {
    pub(super) const fn new(layout: &'a Layout, shown: f64) -> Self {
        Self {
            layout,
            shown,
            grounds: Vec::new(),
            marks: Vec::new(),
            panes: Vec::new(),
        }
    }

    pub(super) fn points(&self, value: f32) -> f32 {
        value * self.layout.scale()
    }

    pub(super) fn advance(&self, size: TextSize) -> f32 {
        self.layout.advance_of(size)
    }

    pub(super) fn width_of(&self, spans: &[Span], size: TextSize) -> f32 {
        let characters: usize = spans.iter().map(|span| columns(&span.text)).sum();
        float(characters) * self.advance(size)
    }

    pub(super) fn ground(&mut self, area: Area, paint: Paint) {
        let rectangle = self.rectangle(area, paint);
        self.grounds.push(rectangle);
    }

    pub(super) fn mark(&mut self, area: Area, paint: Paint) {
        let rectangle = self.rectangle(area, paint);
        self.marks.push(rectangle);
    }

    pub(super) fn outline(&mut self, area: Area, width: f32, paint: Paint) {
        for side in sides(area, width) {
            self.mark(side, paint);
        }
    }

    pub(super) fn dashed(&mut self, area: Area, paint: Paint) {
        let line = self.points(1.0);
        let dash = self.points(DASH);
        let mut along = 0.0;
        while along < area.width {
            let length = dash.min(area.width - along);
            for top in [area.top, area.bottom() - line] {
                self.mark(
                    Area {
                        left: area.left + along,
                        top,
                        width: length,
                        height: line,
                    },
                    paint,
                );
            }
            along += 2.0 * dash;
        }
        along = 0.0;
        while along < area.height {
            let length = dash.min(area.height - along);
            for left in [area.left, area.right() - line] {
                self.mark(
                    Area {
                        left,
                        top: area.top + along,
                        width: line,
                        height: length,
                    },
                    paint,
                );
            }
            along += 2.0 * dash;
        }
    }

    pub(super) fn sprite(&mut self, sprite: Sprite, [x, y]: [f32; 2], pixel: f32, paint: Paint) {
        let side = float(SPRITE_SIDE) * pixel;
        let [left, top] = [(x - side / 2.0).round(), (y - side / 2.0).round()];
        for run in sprite.runs() {
            let area = Area {
                left: left + float(run.start) * pixel,
                top: top + float(run.row) * pixel,
                width: float(run.length) * pixel,
                height: pixel,
            };
            self.mark(area, paint);
        }
    }

    pub(super) fn write(&mut self, at: [f32; 2], size: TextSize, spans: Vec<Span>) -> f32 {
        self.write_faded(at, size, spans, 1.0)
    }

    pub(super) fn write_faded(
        &mut self,
        [left, middle]: [f32; 2],
        size: TextSize,
        spans: Vec<Span>,
        share: f64,
    ) -> f32 {
        let width = self.width_of(&spans, size);
        if spans.is_empty() {
            return width;
        }
        let height = self.layout.line_height_of(size);
        let line = Line::new(0, spans).faded(self.shown).faded(share);
        self.panes.push(Pane {
            left: left.round(),
            size,
            top: 0.0,
            bottom: self.layout.height(),
            lines: vec![Placed {
                top: (middle - height / 2.0).round(),
                line,
                clip: None,
            }],
        });
        width
    }

    fn rectangle(&self, area: Area, paint: Paint) -> Rectangle {
        Rectangle {
            left: area.left.round(),
            top: area.top.round(),
            width: area.width.round().max(0.0),
            height: area.height.round().max(0.0),
            color: paint.dimmed(opacity(self.shown)),
        }
    }
}

pub(super) fn tinted(rgb: [u8; 3], share: f64) -> Paint {
    Paint::shaded(Ink::Rgb(rgb), 0, opacity(share))
}

pub(super) const fn solid(rgb: [u8; 3]) -> Paint {
    Paint::shaded(Ink::Rgb(rgb), 0, OPAQUE)
}

pub(super) fn sides(area: Area, width: f32) -> [Area; 4] {
    [
        Area {
            height: width,
            ..area
        },
        Area {
            top: area.bottom() - width,
            height: width,
            ..area
        },
        Area { width, ..area },
        Area {
            left: area.right() - width,
            width,
            ..area
        },
    ]
}

pub(super) fn inset(area: Area, by: f32) -> Area {
    Area {
        left: area.left + by,
        top: area.top + by,
        width: (area.width - 2.0 * by).max(0.0),
        height: (area.height - 2.0 * by).max(0.0),
    }
}

pub(super) fn truncated(text: &str, room: usize) -> String {
    if text.chars().count() <= room {
        return text.to_owned();
    }
    let mut kept: String = text.chars().take(room.saturating_sub(1)).collect();
    kept.push('…');
    kept
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/view/pen.rs"]
mod tests;
