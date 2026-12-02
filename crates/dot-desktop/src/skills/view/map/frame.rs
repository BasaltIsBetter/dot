use dot_api::{Text, Translator};
use dot_transcript::{Ink, Span};

use crate::canvas::{Paint, TextSize};
use crate::fan::float;
use crate::skills::Held;
use crate::skills::board::{Area, Board, whole_share};
use crate::skills::stock::{FAVORITES_COLOR, OTHERS_COLOR, family_color};
use crate::skills::view::Facts;
use crate::skills::view::pen::{Pen, solid};
use crate::skills::view::text::quiet;

pub(in crate::skills::view) const PICTOGRAM_STAR: &str = "★  ";
const LEGEND_GAP: f32 = 36.0;
const LEGEND_SWATCH: f32 = 8.0;
const LEGEND_SPACE: f32 = 5.0;
const LEGEND_BETWEEN: usize = 3;
const TAG_OFFSET: f32 = 12.0;
const TAG_PADDING: [f32; 2] = [6.0, 2.0];

pub(super) fn draw_gauge(pen: &mut Pen<'_>, board: &Board<'_>, facts: &Facts<'_>) {
    let gauge = board.frame.gauge;
    pen.outline(gauge, pen.points(1.0), Paint::ink(Ink::Faint));
    let used = gauge.height * whole_share(facts.context.used, facts.context.window);
    let filled = Area {
        top: gauge.bottom() - used,
        height: used,
        ..gauge
    };
    pen.mark(filled, Paint::ink(Ink::Receding));
}

pub(super) fn draw_legend(
    pen: &mut Pen<'_>,
    board: &Board<'_>,
    facts: &Facts<'_>,
    translator: &impl Translator,
) {
    let Some(catalog) = facts.skills.catalog() else {
        return;
    };
    let frame = board.frame;
    let line = pen.layout.line_height_of(TextSize::Small);
    let middle = frame.whole.bottom() + pen.points(LEGEND_GAP) + line / 2.0;
    let swatch = pen.points(LEGEND_SWATCH);
    let favorites = format!(
        "{PICTOGRAM_STAR}{}",
        translator.translate(Text::SkillsFavorites)
    );
    let families = catalog
        .families()
        .iter()
        .enumerate()
        .map(|(index, family)| (family.clone(), family_color(Some(index), facts.hue)))
        .filter(|&(_, color)| color != OTHERS_COLOR);
    let gap = float(LEGEND_BETWEEN) * pen.advance(TextSize::Small);
    let mut left = frame.whole.left;
    for (name, color) in std::iter::once((favorites, FAVORITES_COLOR)).chain(families) {
        let spans = vec![quiet(name)];
        let width = swatch + pen.points(LEGEND_SPACE) + pen.width_of(&spans, TextSize::Small);
        if left + width > frame.whole.right() {
            break;
        }
        let top = (middle - swatch / 2.0).round();
        let square = Area {
            left,
            top,
            width: swatch,
            height: swatch,
        };
        pen.mark(square, solid(color));
        let text_left = left + swatch + pen.points(LEGEND_SPACE);
        pen.write([text_left, middle], TextSize::Small, spans);
        left += width + gap;
    }
}

pub(super) fn draw_tag(
    pen: &mut Pen<'_>,
    held: &Held,
    [x, y]: [f32; 2],
    translator: &impl Translator,
) {
    let text = match held {
        Held::Loaded(name) => name.clone(),
        Held::Conversation => translator.translate(Text::SkillsConversation).into_owned(),
        Held::Candidate(_) => return,
    };
    let spans = vec![Span::new(text, Ink::Full)];
    let [across, down] = TAG_PADDING.map(|value| pen.points(value));
    let line = pen.layout.line_height_of(TextSize::Small);
    let tag = Area {
        left: x + pen.points(TAG_OFFSET),
        top: y + pen.points(TAG_OFFSET),
        width: pen.width_of(&spans, TextSize::Small) + 2.0 * across,
        height: line + 2.0 * down,
    };
    pen.mark(tag, Paint::veil(u8::MAX));
    pen.outline(tag, pen.points(1.0), Paint::ink(Ink::Live));
    pen.write(
        [tag.left + across, tag.top + down + line / 2.0],
        TextSize::Small,
        spans,
    );
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/skills/view/map/frame.rs"]
mod tests;
