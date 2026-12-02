use dot_api::{Text, Translator};
use dot_transcript::{Ink, Span};

use crate::canvas::TextSize;
use crate::skills::board::{Area, Board, Candidate, Header, Section};
use crate::skills::stock::{FAVORITES_COLOR, family_color};
use crate::skills::view::Facts;
use crate::skills::view::list::row::STAR;
use crate::skills::view::map::draw_sprite_in;
use crate::skills::view::pen::{Pen, solid, tinted};

pub(super) const SELECTED_FILL: f64 = 0.3;
const RESTING_FILL: f64 = 0.16;
const RULE: f64 = 0.45;
const SECTION_HEIGHT: f32 = 18.0;
const SECTION_SWATCH: f32 = 9.0;
const SECTION_GAP: f32 = 8.0;

pub(super) fn draw_header(
    pen: &mut Pen<'_>,
    header: &Header,
    (board, facts): (&Board<'_>, &Facts<'_>),
    translator: &impl Translator,
) {
    let [left, right] = board.frame.list;
    let color = section_color(header.section, facts);
    let middle = header.top + pen.points(SECTION_HEIGHT) / 2.0;
    let name = match header.section {
        Section::Favorites => translator.translate(Text::SkillsFavorites).into_owned(),
        Section::Family(index) => facts
            .skills
            .catalog()
            .and_then(|catalog| catalog.families().get(index).cloned())
            .unwrap_or_default(),
        Section::Others => translator.translate(Text::SkillsOthers).into_owned(),
    };
    let swatch = pen.points(SECTION_SWATCH);
    let gap = pen.points(SECTION_GAP);
    let mut at = left;
    if header.section == Section::Favorites {
        at += pen.write(
            [left, middle],
            TextSize::Small,
            vec![Span::new(STAR, Ink::Rgb(color))],
        );
    } else {
        pen.mark(
            Area {
                left,
                top: (middle - swatch / 2.0).round(),
                width: swatch,
                height: swatch,
            },
            solid(color),
        );
        at += swatch;
    }
    at += gap;
    at += pen.write(
        [at, middle],
        TextSize::Small,
        vec![Span::new(name.to_uppercase(), Ink::Rgb(color))],
    );
    at += gap;
    at += pen.write(
        [at, middle],
        TextSize::Small,
        vec![Span::new(header.count.to_string(), Ink::Receding)],
    );
    at += gap;
    if at < right {
        pen.mark(
            Area {
                left: at,
                top: middle.round(),
                width: right - at,
                height: pen.points(1.0).round().max(1.0),
            },
            tinted(color, RULE),
        );
    }
}

pub(super) fn draw_square(
    pen: &mut Pen<'_>,
    square: Area,
    candidate: &Candidate<'_>,
    (facts, selected): (&Facts<'_>, bool),
) {
    let color = color_of(candidate, facts);
    let fill = if selected {
        SELECTED_FILL
    } else {
        RESTING_FILL
    };
    pen.ground(square, tinted(color, fill));
    if selected {
        pen.outline(square, pen.points(1.0), solid(color));
    } else {
        pen.dashed(square, solid(color));
    }
    if facts.sprites {
        let centre = [
            square.left + square.width / 2.0,
            square.top + square.height / 2.0,
        ];
        draw_sprite_in(
            pen,
            Some(candidate.entry.sprite),
            (square.width, centre),
            solid(color),
        );
    }
}

pub(super) fn color_of(candidate: &Candidate<'_>, facts: &Facts<'_>) -> [u8; 3] {
    if candidate.section == Section::Favorites {
        return FAVORITES_COLOR;
    }
    family_color(candidate.entry.family, facts.hue)
}

fn section_color(section: Section, facts: &Facts<'_>) -> [u8; 3] {
    match section {
        Section::Favorites => FAVORITES_COLOR,
        Section::Family(index) => family_color(Some(index), facts.hue),
        Section::Others => family_color(None, facts.hue),
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/skills/view/list/section.rs"]
mod tests;
