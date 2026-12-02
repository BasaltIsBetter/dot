use std::time::Instant;

use dot_transcript::{Ink, Span, opacity};

use crate::canvas::Paint;
use crate::fan::float;
use crate::skills::SkillsPage;
use crate::skills::board::{Amount, Area, Label, fitted};
use crate::skills::stock::{Entry, FAVORITES_COLOR, SPRITE_SIDE, Sprite, family_color};
use crate::skills::view::Facts;
use crate::skills::view::pen::{Pen, inset, solid, tinted};
use crate::skills::view::text::{name_spans, tokens};

pub(super) const TILE_FILL: f64 = 0.3;
const CHIP_VEIL: f64 = 0.86;
const TILE_PADDING: f32 = 3.0;
const CHIP_PADDING: [f32; 2] = [5.0, 1.0];
const CHIP_EDGE: f32 = 2.0;
const NAME_ROOM: f32 = 22.0;
const SPRITE_SHARE: f32 = 0.6;
const SPRITE_PIXELS: [f32; 2] = [2.0, 6.0];
const AMOUNT_GAP: &str = "  ";

struct Chip<'a> {
    area: Area,
    label: Label,
    amount: String,
    entry: Option<&'a Entry>,
}

impl SkillsPage {
    pub(super) fn draw_tile(
        &self,
        pen: &mut Pen<'_>,
        (area, cost, name): (Area, u64, &str),
        (hovered, shown): (bool, f64),
        (facts, now): (&Facts<'_>, Instant),
    ) {
        let entry = facts
            .skills
            .catalog()
            .and_then(|catalog| catalog.entry(name));
        let color = if facts.favorites.iter().any(|favorite| favorite == name) {
            FAVORITES_COLOR
        } else {
            family_color(entry.and_then(|entry| entry.family), facts.hue)
        };
        let fade = opacity(shown);
        pen.ground(area, tinted(color, TILE_FILL).dimmed(fade));
        let heat = opacity(self.flash_of(name, now));
        let border = if hovered {
            Paint::ink(Ink::Full)
        } else {
            Paint::shaded(Ink::Rgb(color), heat, u8::MAX)
        };
        pen.outline(area, pen.points(1.0), border.dimmed(fade));
        if heat > 0 {
            let fill = tinted(color, TILE_FILL).rgb_in(dot_transcript::Palette::default());
            let glow = Paint::shaded(Ink::Rgb(fill), heat, u8::MAX);
            pen.outline(inset(area, pen.points(1.0)), pen.points(1.0), glow);
        }

        let padding = pen.points(1.0 + TILE_PADDING);
        let room = [area.width, area.height].map(|side| side - pen.points(NAME_ROOM));
        let amount = tokens(cost);
        let label = fitted(name, &amount, room, pen.layout);
        let chip = chip_area(pen, (area, padding), (&label, &amount));
        if facts.sprites {
            let top = chip.bottom();
            let bottom = area.bottom() - padding;
            let space = (area.width - 2.0 * padding).min(bottom - top);
            let centre = [area.left + area.width / 2.0, top + (bottom - top) / 2.0];
            let paint = solid(color).dimmed(fade);
            draw_sprite_in(pen, entry.map(|entry| entry.sprite), (space, centre), paint);
        }
        let chip = Chip {
            area: chip,
            label,
            amount,
            entry,
        };
        draw_chip(pen, &chip, (color, shown));
    }
}

pub(in crate::skills::view) fn draw_sprite_in(
    pen: &mut Pen<'_>,
    sprite: Option<Sprite>,
    (space, centre): (f32, [f32; 2]),
    paint: Paint,
) {
    let Some(sprite) = sprite else {
        return;
    };
    let side = float(SPRITE_SIDE);
    let space = space / pen.points(1.0);
    let [smallest, largest] = SPRITE_PIXELS;
    if space < smallest * side {
        return;
    }
    let pixel = (space * SPRITE_SHARE / side)
        .floor()
        .clamp(smallest, largest);
    pen.sprite(sprite, centre, pen.points(pixel).round().max(1.0), paint);
}

fn chip_area(pen: &Pen<'_>, (area, padding): (Area, f32), (label, amount): (&Label, &str)) -> Area {
    let [across, down] = CHIP_PADDING.map(|value| pen.points(value));
    let widest = label
        .lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or_default();
    let beside = if label.amount == Amount::Beside {
        amount.chars().count() + AMOUNT_GAP.len()
    } else {
        0
    };
    let width =
        float(widest + beside) * pen.advance(label.size) + 2.0 * across + pen.points(CHIP_EDGE);
    Area {
        left: area.left + padding,
        top: area.top + padding,
        width: width.min(area.width - 2.0 * padding).max(0.0),
        height: (label.height + 2.0 * down)
            .min(area.height - 2.0 * padding)
            .max(0.0),
    }
}

fn draw_chip(pen: &mut Pen<'_>, chip: &Chip<'_>, (color, shown): ([u8; 3], f64)) {
    let fade = opacity(shown);
    let area = chip.area;
    pen.mark(area, Paint::veil(opacity(CHIP_VEIL)).dimmed(fade));
    let edge = Area {
        width: pen.points(CHIP_EDGE).min(area.width),
        ..area
    };
    pen.mark(edge, solid(color).dimmed(fade));
    let [across, down] = CHIP_PADDING.map(|value| pen.points(value));
    let label = &chip.label;
    let line = pen.layout.line_height_of(label.size);
    let left = area.left + pen.points(CHIP_EDGE) + across;
    let mut middle = area.top + down + line / 2.0;
    for (index, text) in label.lines.iter().enumerate() {
        let mut spans = if label.lines.len() == 1 {
            name_spans(chip.entry, text, [Ink::Full, Ink::Full])
        } else {
            vec![Span::new(text.clone(), Ink::Full)]
        };
        if index == 0 && label.amount == Amount::Beside {
            spans.push(Span::new(
                format!("{AMOUNT_GAP}{}", chip.amount),
                Ink::Secondary,
            ));
        }
        pen.write_faded([left, middle], label.size, spans, shown);
        middle += line;
    }
    if label.amount == Amount::Below {
        let amount = vec![Span::new(chip.amount.clone(), Ink::Secondary)];
        pen.write_faded([left, middle], label.size, amount, shown);
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/skills/view/map/tile.rs"]
mod tests;
