use dot_api::Translator;
use dot_transcript::{Ink, Line, Span, opacity, rows, to_f32};

use crate::canvas::{Paint, TextSize};
use crate::settings::catalog::Setting;
use crate::settings::view::draw::{HAIRLINE, ROW, pane, rectangle, width_of};
use crate::settings::view::{Drawn, Hit, Look, Row};

const BAR: f32 = 160.0;
const BAR_TO_NAME: f32 = 14.0;
const FILL: f32 = 2.0;
const KNOB_WIDTH: f32 = 2.0;
const KNOB_HEIGHT: f32 = 10.0;
const REACH: f32 = 8.0;
const TRACK_INK: Ink = Ink::Faint;
const SILENCED: f64 = 0.4;

pub(super) fn level<T: Translator>(
    drawn: &mut Drawn,
    setting: Setting,
    look: &Look<'_, T>,
    row: &Row<'_>,
) {
    let layout = row.layout;
    let height = layout.scaled(ROW);
    let options = setting.options();
    let chosen = setting.chosen(look.settings);
    let widest = setting.option_name(options.saturating_sub(1), look.translator);
    let name = setting.option_name(chosen, look.translator);
    let advance = layout.advance_of(TextSize::Regular);
    let name_left = row.frame.right() - width_of(&widest) * advance;
    let width = layout.scaled(BAR);
    let left = (name_left - layout.scaled(BAR_TO_NAME) - width).round();
    let middle = (row.top + height / 2.0).round();
    let alpha = if look.settings.sound.is_on() {
        row.alpha
    } else {
        row.alpha * SILENCED
    };
    let ink = if look.settings.sound.is_on() {
        row.ink
    } else {
        TRACK_INK
    };
    let filled = width * to_f32(fraction(chosen, options));

    let track = Paint::shaded(TRACK_INK, 0, opacity(alpha));
    let paint = Paint::shaded(ink, row.heat, opacity(alpha));
    drawn
        .marks
        .push(rectangle([left, middle, width, HAIRLINE], track));
    let thickness = layout.scaled(FILL);
    drawn.marks.push(rectangle(
        [left, middle - thickness / 2.0, filled, thickness],
        paint,
    ));
    let knob = [
        (left + filled - layout.scaled(KNOB_WIDTH) / 2.0).round(),
        (middle - layout.scaled(KNOB_HEIGHT) / 2.0).round(),
        layout.scaled(KNOB_WIDTH),
        layout.scaled(KNOB_HEIGHT),
    ];
    drawn.marks.push(rectangle(knob, paint));
    let reach = layout.scaled(REACH);
    drawn.hits.push((
        [left - reach, row.top, width + 2.0 * reach, height],
        Hit::Slide(setting, [left, width]),
    ));

    let text_top = layout.text_top(TextSize::Regular, row.top, height);
    let line = Line::new(0, vec![Span::new(name.as_str(), ink).heated(row.heat)]).faded(alpha);
    let name_right = row.frame.right() - width_of(&name) * advance;
    drawn
        .panes
        .push(pane(name_right, TextSize::Regular, text_top, line));
}

pub(crate) fn option_at(x: f32, [left, width]: [f32; 2], options: usize) -> usize {
    let last = options.saturating_sub(1);
    if width <= 0.0 {
        return 0;
    }
    let share = f64::from(((x - left) / width).clamp(0.0, 1.0));
    dot_transcript::index((share * rows(last)).round()).min(last)
}

fn fraction(chosen: usize, options: usize) -> f64 {
    let last = options.saturating_sub(1).max(1);
    rows(chosen) / rows(last)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/settings/view/level.rs"]
mod tests;
