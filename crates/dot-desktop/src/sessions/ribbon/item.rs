use std::time::Instant;

use crate::canvas::{Layout, Paint, Pane, Rectangle, TextSize, corners};
use crate::conversation::Stage;
use crate::sessions::card::Card;
use crate::sessions::ribbon::scroll::Scroll;
use crate::sessions::ribbon::state::{Glyph, Standing};
use dot_transcript::{Face, Ink, Line, OPAQUE, Placed, Span, Style, opacity, truncated};

const ITEM_PADDING: f32 = 7.0;
const SQUARE: f32 = 5.0;
const SQUARE_GAP: f32 = 6.0;
const LONGEST_NAME: usize = 24;
const GLYPH_GAP: char = ' ';
const QUIET_SQUARE: u8 = 140;
const ASKING_GROUND: u8 = 36;
const ASKING_EDGE: u8 = 179;
pub(super) const LIT_GROUND: Ink = Ink::Trace;
const NAME_INK: Ink = Ink::Receding;
const LIT_NAME_INK: Ink = Ink::Full;

pub(super) struct Item<'a> {
    pub(super) card: &'a Card,
    standing: Standing,
    pub(super) glyph: Option<Glyph>,
    name: String,
}

pub(super) struct Drawn {
    pub(super) veils: Vec<Rectangle>,
    pub(super) pane: Option<Pane>,
}

#[derive(Clone, Copy)]
pub(super) struct Look {
    pub(super) hovered: bool,
    pub(super) pulse: u8,
    pub(super) bottom: f32,
}

impl<'a> Item<'a> {
    pub(super) fn of(card: &'a Card, now: Instant) -> Self {
        let standing = Standing::of(card, now);
        Self {
            card,
            standing,
            glyph: standing.glyph(card),
            name: truncated(&card.name, LONGEST_NAME),
        }
    }

    pub(super) fn width(&self, stage: &Stage, advance: f32) -> f32 {
        let text = to_points(self.characters().count()) * advance;
        (stage.points(ITEM_PADDING + SQUARE + SQUARE_GAP) + text).round()
            + stage.points(ITEM_PADDING)
    }

    pub(super) fn draw(
        &self,
        bounds: [f32; 4],
        (stage, layout): (&Stage, &Layout),
        look: Look,
        scroll: &Scroll,
    ) -> Drawn {
        let [left, top, width, height] = bounds;
        let colour = self.card.colour;
        let lit = self.standing.is_lit();
        let mut veils = Vec::new();
        if self.standing == Standing::Asking {
            veils.push(rectangle(bounds, Paint::shaded(colour, 0, ASKING_GROUND)));
            let edge = Paint::shaded(colour, 0, ASKING_EDGE);
            veils.extend(corners(bounds, width.max(height), edge));
        } else if lit || look.hovered {
            veils.push(rectangle(bounds, Paint::ink(LIT_GROUND)));
        }
        veils.retain_mut(|veil| scroll.cut(veil));
        let side = stage.points(SQUARE);
        let square_left = left + stage.points(ITEM_PADDING);
        let square_shown = scroll.shown([square_left, square_left + side]);
        if square_shown > 0.0 {
            let dim = if lit { OPAQUE } else { QUIET_SQUARE };
            let paint = Paint::shaded(colour, 0, dim).dimmed(opacity(f64::from(square_shown)));
            let square_top = (top + (height - side) / 2.0).round();
            veils.push(rectangle([square_left, square_top, side, side], paint));
        }
        let text_left = square_left + side + stage.points(SQUARE_GAP);
        let name_ink = if lit || look.hovered {
            LIT_NAME_INK
        } else {
            NAME_INK
        };
        let pane = self.text(
            (text_left, layout.advance_of(TextSize::Small)),
            (name_ink, look.pulse),
            scroll,
        );
        Drawn {
            veils,
            pane: pane.map(|(left, spans)| Pane {
                left,
                size: TextSize::Small,
                top: 0.0,
                bottom: look.bottom,
                lines: vec![Placed {
                    top: layout.text_top(TextSize::Small, top, height),
                    line: Line::new(0, spans),
                    clip: None,
                }],
            }),
        }
    }

    fn text(
        &self,
        (left, advance): (f32, f32),
        (name_ink, pulse): (Ink, u8),
        scroll: &Scroll,
    ) -> Option<(f32, Vec<Span>)> {
        let glyph = self.glyph.map(|glyph| shown_glyph(glyph, pulse));
        let mut first = None;
        let mut spans: Vec<Span> = Vec::new();
        for (index, (character, kind)) in self.characters().enumerate() {
            let x = left + to_points(index) * advance;
            let shown = scroll.shown([x, x + advance]);
            if shown <= 0.0 {
                if first.is_some() {
                    break;
                }
                continue;
            }
            first.get_or_insert(x);
            let (ink, style) = match (kind, glyph) {
                (Kind::Glyph, Some((ink, style))) => (ink, style),
                _ => (name_ink, Style::default()),
            };
            let ink = faded(ink, shown);
            match spans.last_mut() {
                Some(last) if last.ink == ink && last.style == style => last.text.push(character),
                _ => spans.push(Span::new(character.to_string(), ink).styled(style)),
            }
        }
        first.map(|left| (left, spans))
    }

    fn characters(&self) -> impl Iterator<Item = (char, Kind)> + '_ {
        let glyph = self.glyph.into_iter().flat_map(|glyph| {
            std::iter::once((GLYPH_GAP, Kind::Name))
                .chain(glyph.text.chars().map(|character| (character, Kind::Glyph)))
        });
        self.name
            .chars()
            .map(|character| (character, Kind::Name))
            .chain(glyph)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Name,
    Glyph,
}

fn shown_glyph(glyph: Glyph, pulse: u8) -> (Ink, Style) {
    let ink = match glyph.ink {
        Ink::Rgb(colour) if glyph.pulses => Ink::Rgb(colour.map(|channel| dimmed(channel, pulse))),
        ink => ink,
    };
    let face = if glyph.bold {
        Face::Bold
    } else {
        Face::Regular
    };
    (
        ink,
        Style {
            face,
            ..Style::default()
        },
    )
}

fn faded(ink: Ink, shown: f32) -> Ink {
    if shown >= 1.0 {
        return ink;
    }
    let share = opacity(f64::from(shown));
    Ink::Rgb(ink.rgb().map(|channel| dimmed(channel, share)))
}

fn dimmed(channel: u8, share: u8) -> u8 {
    let dimmed = u16::from(channel) * u16::from(share) / u16::from(u8::MAX);
    u8::try_from(dimmed).unwrap_or(u8::MAX)
}

pub(super) const fn rectangle([left, top, width, height]: [f32; 4], color: Paint) -> Rectangle {
    Rectangle {
        left,
        top,
        width,
        height,
        color,
    }
}

pub(super) fn to_points(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}
