use std::collections::HashMap;
use std::mem;

use glyphon::{
    Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, Style, TextArea, TextBounds, Weight,
};

use crate::canvas::layout::TextSize;
use crate::canvas::scene::Run;
use dot_transcript::{Face, Palette};

const FAMILY: &str = "JetBrains Mono";
const FACES: [Face; 4] = [Face::Regular, Face::Bold, Face::Italic, Face::BoldItalic];

#[derive(Default)]
pub(super) struct Shelf {
    shaped: [HashMap<String, Shaped>; FACES.len()],
    unused: [HashMap<String, Shaped>; FACES.len()],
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
        layers: &[&[Run<'_>]],
        (size, metrics): (TextSize, Metrics),
    ) {
        mem::swap(&mut self.shaped, &mut self.unused);
        if self.metrics != Some(metrics) {
            self.unused.iter_mut().for_each(HashMap::clear);
            self.metrics = Some(metrics);
        }

        let spans = layers
            .iter()
            .copied()
            .flatten()
            .filter(|run| run.size == size)
            .flat_map(|run| &run.line.spans)
            .filter(|span| !span.text.is_empty());
        for span in spans {
            let (text, face) = (span.text.as_str(), span.style.face);
            let shaped = &mut self.shaped[face_index(face)];
            if shaped.contains_key(text) {
                continue;
            }
            let (text, kept) = self.unused[face_index(face)]
                .remove_entry(text)
                .unwrap_or_else(|| (text.to_owned(), shape(font_system, (text, face), metrics)));
            shaped.insert(text, kept);
        }
        self.unused.iter_mut().for_each(HashMap::clear);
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
            let shaped = self.shaped[face_index(span.style.face)].get(span.text.as_str())?;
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

fn shape(font_system: &mut FontSystem, (text, face): (&str, Face), metrics: Metrics) -> Shaped {
    let font = set_in(Attrs::new().family(Family::Name(FAMILY)), face);
    let mut buffer = Buffer::new_empty(metrics);
    buffer.set_text(text, &font, Shaping::Basic, None);
    buffer.shape_until_scroll(font_system, false);
    let width = buffer.layout_runs().map(|line| line.line_w).sum();
    Shaped { buffer, width }
}

fn set_in(font: Attrs<'_>, face: Face) -> Attrs<'_> {
    let font = if face.is_bold() {
        font.weight(Weight::BOLD)
    } else {
        font
    };
    if face.is_italic() {
        font.style(Style::Italic)
    } else {
        font
    }
}

const fn face_index(face: Face) -> usize {
    match face {
        Face::Regular => 0,
        Face::Bold => 1,
        Face::Italic => 2,
        Face::BoldItalic => 3,
    }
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
