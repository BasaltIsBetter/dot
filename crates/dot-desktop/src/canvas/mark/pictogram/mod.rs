mod rule;

use self::rule::{Arms, Cell};
use crate::canvas::layout::{Layout, TextSize};
use crate::canvas::mark::icon::{Fine, Icon};
use crate::canvas::mark::shape::{Paint, Rectangle};
use crate::canvas::scene::{Pane, Scene};
use dot_transcript::{Glyph, Placed};

const PICTOGRAMS: [(char, Icon); 9] = [
    ('▤', Icon::Tool(Glyph::Read)),
    ('⌕', Icon::Tool(Glyph::Search)),
    ('✎', Icon::Tool(Glyph::Edit)),
    ('⧉', Icon::Tool(Glyph::Agents)),
    ('↶', Icon::Back),
    ('↷', Icon::Forward),
    ('★', Icon::Star),
    ('☆', Icon::HollowStar),
    ('▦', Icon::Grid),
];
const FINE: [(char, Fine); 3] = [('↗', Fine::Opens), ('↵', Fine::Enter), ('✚', Fine::Create)];
const IN_THEIR_PLACE: char = ' ';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drawing {
    Dots(Icon),
    Fine(Fine),
    Rule(Arms),
}

impl Scene {
    pub(crate) fn draw_pictograms(&mut self) {
        let layout = &self.layout;
        let mut drawn = Vec::new();
        for pane in &mut self.panes {
            let frame = pane_frame(pane);
            for placed in &mut pane.lines {
                drawn.extend(pictograms_of(placed, frame, layout));
            }
        }
        self.marks.extend(drawn);
    }
}

fn drawing_of(character: char, ruled: bool) -> Option<Drawing> {
    if ruled && let Some(arms) = Arms::of(character) {
        return Some(Drawing::Rule(arms));
    }
    glyph_of(character)
}

fn glyph_of(character: char) -> Option<Drawing> {
    let dots = PICTOGRAMS
        .iter()
        .find(|(drawn, _)| *drawn == character)
        .map(|&(_, icon)| Drawing::Dots(icon));
    dots.or_else(|| {
        FINE.iter()
            .find(|(drawn, _)| *drawn == character)
            .map(|&(_, fine)| Drawing::Fine(fine))
    })
}

#[derive(Clone, Copy)]
struct PaneFrame {
    left: f32,
    size: TextSize,
    clip: [f32; 2],
}

const fn pane_frame(pane: &Pane) -> PaneFrame {
    PaneFrame {
        left: pane.left,
        size: pane.size,
        clip: [pane.top, pane.bottom],
    }
}

fn pictograms_of(placed: &mut Placed, pane: PaneFrame, layout: &Layout) -> Vec<Rectangle> {
    let has_any = placed.line.spans.iter().any(|span| {
        let ruled = span.style.ruled;
        span.text
            .chars()
            .any(|character| drawing_of(character, ruled).is_some())
    });
    if !has_any {
        return Vec::new();
    }
    let advance = layout.advance_of(pane.size);
    let dot = layout.icon_dot();
    let line_height = layout.line_height_of(pane.size);
    let top = (placed.top + (line_height - Icon::height() * dot) / 2.0).round();
    let clip = placed.clip.map_or(pane.clip, |[above, below]| {
        [above.max(pane.clip[0]), below.min(pane.clip[1])]
    });
    let [clip_top, clip_bottom] = clip;
    let alpha = placed.line.alpha;
    let x = |column: u16| {
        (pane.left + f32::from(placed.line.indent.saturating_add(column)) * advance).round()
    };
    let mut column = u16::from(0_u8);
    let mut drawn = Vec::new();
    for span in &mut placed.line.spans {
        let color = Paint::shaded(span.ink, span.heat, alpha);
        let ruled = span.style.ruled;
        let mut replaced = false;
        for character in span.text.chars() {
            if let Some(drawing) = drawing_of(character, ruled) {
                replaced = true;
                let left = x(column);
                let shown = |rectangle: &Rectangle| {
                    rectangle.top >= clip_top && rectangle.top + rectangle.height <= clip_bottom
                };
                match drawing {
                    Drawing::Dots(icon) => {
                        drawn.extend(icon.drawn([left, top], dot, color).filter(shown));
                    }
                    Drawing::Fine(fine) => {
                        let cell = [left, placed.top, advance, line_height];
                        drawn.extend(fine.drawn(cell, layout, color).into_iter().filter(shown));
                    }
                    Drawing::Rule(arms) => {
                        let cell = Cell {
                            left,
                            right: x(column.saturating_add(1)),
                            top: placed.top.round(),
                            bottom: (placed.top + line_height).round(),
                        };
                        let lines = arms.drawn(cell, layout, color).into_iter();
                        drawn.extend(
                            lines.filter_map(|mut rule| rule.clip_to(clip).then_some(rule)),
                        );
                    }
                }
            }
            column = column.saturating_add(1);
        }
        if replaced {
            span.text = span
                .text
                .chars()
                .map(|character| {
                    if drawing_of(character, ruled).is_some() {
                        IN_THEIR_PLACE
                    } else {
                        character
                    }
                })
                .collect();
        }
    }
    drawn
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/canvas/mark/pictogram/mod.rs"]
mod tests;
