use dot_api::{Effort, Model, Text, Translator};
use dot_transcript::{Ink, Span};

use super::{Anchor, Pen, SEPARATOR, figure, plain};
use crate::canvas::{Outline, Paint};
use crate::fan::Fan;
use crate::fan::scale::{Dial, Scale};

const BACKDROP: u8 = 235;
const ACROSS_BACKDROP: [f32; 4] = [70.0, 24.0, 70.0, 40.0];
const DOWN_BACKDROP: [f32; 4] = [100.0, 22.0, 30.0, 22.0];
const TICK: f32 = 5.0;
const TICK_STROKE: f32 = 1.5;
const CURRENT_RADIUS: f32 = 3.0;
const LABEL_GAP: f32 = 18.0;
const ACROSS_READOUT_BELOW: f32 = 48.0;
const DOWN_READOUT_BESIDE: f32 = 32.0;
const DOWN_READOUT_ABOVE: f32 = 8.0;
const EFFORT_GLYPH: &str = "◇";

impl Fan {
    pub(super) fn draw_scale(
        &self,
        pen: &mut Pen<'_>,
        scale: &Scale,
        translator: &impl Translator,
    ) {
        let across = scale.dial.is_across();
        let [first, last] = [scale.point(0), scale.end()];
        let [before, above, after, below] = if across {
            ACROSS_BACKDROP
        } else {
            DOWN_BACKDROP
        }
        .map(|reach| pen.points(reach));
        let backdrop = Outline::Plate {
            left: first[0] - before,
            top: first[1] - above,
            right: if across { last[0] } else { first[0] } + after,
            bottom: if across { first[1] } else { last[1] } + below,
        };
        pen.figure(backdrop, Paint::veil(BACKDROP));
        let line = Outline::Segment {
            from: first,
            to: last,
            width: pen.stroke(),
        };
        pen.figure(line, Paint::ink(Ink::Faint));

        let picked = scale.picked(self.hand);
        for visual in 0..scale.dial.count() {
            let value = scale.visual_of(visual);
            draw_step(pen, scale, (visual, value == picked), translator);
        }

        let mut readout = vec![figure(shown_name(scale.dial, picked, translator))];
        if picked == scale.current {
            let current = translator.translate(Text::FanCurrent);
            readout.push(plain(format!("{SEPARATOR}{current}")));
        }
        let at = if across {
            [scale.start[0], first[1] + pen.points(ACROSS_READOUT_BELOW)]
        } else {
            let beside = scale.start[0] + pen.points(DOWN_READOUT_BESIDE);
            let hand = self.hand[1].min(last[1]).max(first[1]);
            [beside, hand - pen.points(DOWN_READOUT_ABOVE)]
        };
        pen.readout(at, readout);
    }
}

fn draw_step(
    pen: &mut Pen<'_>,
    scale: &Scale,
    (visual, picked): (usize, bool),
    translator: &impl Translator,
) {
    let across = scale.dial.is_across();
    let value = scale.visual_of(visual);
    let [x, y] = scale.point(visual);
    let tick = pen.points(TICK);
    let (from, to) = if across {
        ([x, y - tick], [x, y + tick])
    } else {
        ([x - tick, y], [x + tick, y])
    };
    let tick_ink = if picked { Ink::Live } else { Ink::Faint };
    let width = pen.points(TICK_STROKE);
    pen.figure(Outline::Segment { from, to, width }, Paint::ink(tick_ink));
    if value == scale.current {
        let dot = Outline::Disc {
            centre: [x, y],
            radius: pen.points(CURRENT_RADIUS),
        };
        pen.figure(dot, Paint::ink(Ink::Full));
    }

    let ink = if picked {
        Ink::Live
    } else if value == scale.current {
        Ink::Full
    } else {
        Ink::Secondary
    };
    let label = vec![Span::new(shown_name(scale.dial, value, translator), ink)];
    let gap = pen.points(LABEL_GAP);
    if across {
        pen.write([x, y + gap], Anchor::Middle, label);
    } else {
        pen.write([x - gap, y], Anchor::End, label);
    }
}

fn shown_name(dial: Dial, value: usize, translator: &impl Translator) -> String {
    match dial {
        Dial::Model => Model::ALL
            .get(value)
            .map_or_else(String::new, |model| model.name.to_owned()),
        Dial::Effort => Effort::ALL.get(value).map_or_else(String::new, |effort| {
            format!("{EFFORT_GLYPH} {}", translator.translate(effort.text()))
        }),
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/fan/draw/scale.rs"]
mod tests;
