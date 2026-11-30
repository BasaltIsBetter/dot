use std::collections::HashMap;
use std::mem;

use glyphon::{Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, TextArea, TextBounds};

use crate::canvas::layout::TextSize;
use crate::canvas::scene::Run;
use dot_transcript::Palette;

const FAMILY: &str = "JetBrains Mono";

#[derive(Default)]
pub(super) struct Shelf {
    shaped: HashMap<String, Shaped>,
    unused: HashMap<String, Shaped>,
    metrics: Option<Metrics>,
}

struct Shaped {
    buffer: Buffer,
    width: f32,
}

impl Shelf {
    pub(super) fn keep_shaped(
        &mut self,
        font_system: &mut FontSystem,
        runs: &[Run<'_>],
        (size, metrics): (TextSize, Metrics),
    ) {
        mem::swap(&mut self.shaped, &mut self.unused);
        if self.metrics != Some(metrics) {
            self.unused.clear();
            self.metrics = Some(metrics);
        }

        let texts = runs
            .iter()
            .filter(|run| run.size == size)
            .flat_map(|run| &run.line.spans)
            .map(|span| span.text.as_str())
            .filter(|text| !text.is_empty());
        for text in texts {
            if self.shaped.contains_key(text) {
                continue;
            }
            let (text, shaped) = self
                .unused
                .remove_entry(text)
                .unwrap_or_else(|| (text.to_owned(), shape(font_system, text, metrics)));
            self.shaped.insert(text, shaped);
        }
        self.unused.clear();
    }

    pub(super) fn areas<'a>(
        &'a self,
        run: &Run<'_>,
        palette: Palette,
        right: i32,
    ) -> impl Iterator<Item = TextArea<'a>> {
        let bounds = TextBounds {
            left: 0,
            top: pixel(run.clip[0]),
            right,
            bottom: pixel(run.clip[1]),
        };
        let mut left = run.left;
        run.line.spans.iter().filter_map(move |span| {
            let shaped = self.shaped.get(span.text.as_str())?;
            let area = TextArea {
                buffer: &shaped.buffer,
                left,
                top: run.top,
                scale: 1.0,
                bounds,
                default_color: color(run.line.rgb_of(span, &palette)),
                custom_glyphs: &[],
            };
            left += shaped.width;
            Some(area)
        })
    }
}

fn shape(font_system: &mut FontSystem, text: &str, metrics: Metrics) -> Shaped {
    let font = Attrs::new().family(Family::Name(FAMILY));
    let mut buffer = Buffer::new_empty(metrics);
    buffer.set_text(text, &font, Shaping::Basic, None);
    buffer.shape_until_scroll(font_system, false);
    let width = buffer.layout_runs().map(|line| line.line_w).sum();
    Shaped { buffer, width }
}

fn color([red, green, blue]: [u8; 3]) -> Color {
    Color::rgb(red, green, blue)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "clip edges are window coordinates, far inside the range of i32; the cast saturates"
)]
fn pixel(coordinate: f32) -> i32 {
    coordinate.round() as i32
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/canvas/gpu/text/shelf.rs"]
mod tests;
