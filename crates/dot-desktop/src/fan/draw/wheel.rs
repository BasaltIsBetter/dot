use dot_api::{Text, Translator};
use dot_transcript::{Ink, Span};

use super::{Anchor, Look, Pen, READOUT_OFFSET, SEPARATOR, figure, plain};
use crate::canvas::{Arc, Outline, Paint, Ring};
use crate::fan::Fan;
use crate::fan::wheel::{Aim, Choice, DEAD_ZONE, GATE, LABEL_RADIUS, arc_half_degrees, point_at};

const BACKDROP_RADIUS: f32 = 112.0;
const BACKDROP: u8 = 230;
const ORIGIN_RADIUS: f32 = 2.5;
const DASH: f32 = 3.0;
const GATE_PASSED: u8 = 128;
const LINK_PASSED: u8 = 179;
const SIDEWAYS: f32 = 0.3;

impl Fan {
    pub(super) fn draw_wheel(&self, pen: &mut Pen<'_>, look: &Look<'_, impl Translator>) {
        let origin = self.origin;
        let aim = self.aim();
        let stroke = pen.stroke();
        let live = |alpha: u8| Paint::ink(Ink::Live).faded(alpha);
        let disc = |radius: f32| Outline::Disc {
            centre: origin,
            radius,
        };
        let gate = Ring::whole(origin, pen.points(GATE), stroke);

        pen.figure(disc(pen.points(BACKDROP_RADIUS)), Paint::veil(BACKDROP));
        let dead_zone = Ring::whole(origin, pen.points(DEAD_ZONE), stroke);
        pen.figure(Outline::Ring(dead_zone), Paint::ink(Ink::Faint));
        let dashed = Ring {
            dash: Some(pen.points(DASH)),
            ..gate
        };
        let gate_paint = if aim.passed {
            live(GATE_PASSED)
        } else {
            Paint::ink(Ink::Faint)
        };
        pen.figure(Outline::Ring(dashed), gate_paint);
        pen.figure(disc(pen.points(ORIGIN_RADIUS)), Paint::ink(Ink::Full));

        if let Some(index) = aim
            .sector
            .filter(|&index| self.sectors[index].refusal.is_none())
        {
            let arc = Arc {
                middle: self.sectors[index].degrees.to_radians(),
                half: arc_half_degrees(&self.sectors, index).to_radians(),
            };
            let ink = if aim.passed { Ink::Live } else { Ink::Full };
            let ring = Ring {
                arc: Some(arc),
                ..gate
            };
            pen.figure(Outline::Ring(ring), Paint::ink(ink));
        }
        let dead_zone = pen.points(DEAD_ZONE);
        if aim.distance >= dead_zone {
            let share = dead_zone / aim.distance;
            let from =
                [0, 1].map(|axis| (self.hand[axis] - origin[axis]).mul_add(share, origin[axis]));
            let link = Outline::Segment {
                from,
                to: self.hand,
                width: stroke,
            };
            let paint = if aim.passed {
                live(LINK_PASSED)
            } else {
                Paint::ink(Ink::Receding)
            };
            pen.figure(link, paint);
        }

        self.write_labels(pen, aim, look.translator);
        let offset = pen.points(READOUT_OFFSET);
        let readout = self.wheel_readout(aim, look);
        pen.readout([self.hand[0] + offset, self.hand[1] + offset], readout);
    }

    fn write_labels(&self, pen: &mut Pen<'_>, aim: Aim, translator: &impl Translator) {
        for (index, sector) in self.sectors.iter().enumerate() {
            let active = aim.sector == Some(index);
            let ink = if sector.refusal.is_some() {
                Ink::Faint
            } else if active && aim.passed {
                Ink::Live
            } else if active {
                Ink::Full
            } else {
                Ink::Secondary
            };
            let at = point_at(self.origin, sector.degrees, pen.points(LABEL_RADIUS));
            let name = named(sector.choice, translator);
            pen.write_on_a_plate(at, anchor_for(sector.degrees), vec![Span::new(name, ink)]);
        }
    }

    fn wheel_readout(&self, aim: Aim, look: &Look<'_, impl Translator>) -> Vec<Span> {
        let translator = look.translator;
        let Some(sector) = aim.sector.map(|index| self.sectors[index]) else {
            return if self.sticky {
                vec![plain(translator.translate(Text::FanRightClickCloses))]
            } else {
                Vec::new()
            };
        };
        if let Some(refusal) = sector.refusal {
            return vec![plain(translator.translate(refusal))];
        }
        let name = named(sector.choice, translator);
        match sector.choice {
            Choice::Clear if aim.passed => {
                let all = translator.translate(Text::FanAll);
                vec![
                    figure(translator.count(Text::FanExchanges, look.exchanges)),
                    plain(format!("{SEPARATOR}{all}")),
                ]
            }
            Choice::Clear => {
                let further = translator.translate(Text::FanPullFurther);
                vec![plain(format!("{name}{SEPARATOR}{further}"))]
            }
            Choice::Effort | Choice::Model | Choice::Skills => {
                let circle = translator.translate(Text::FanPassTheCircle);
                vec![plain(format!("{name}{SEPARATOR}{circle}"))]
            }
        }
    }
}

fn named(choice: Choice, translator: &impl Translator) -> String {
    format!(
        "{} {}",
        choice.glyph(),
        translator.translate(choice.label())
    )
}

fn anchor_for(degrees: f32) -> Anchor {
    let cosine = degrees.to_radians().cos();
    if cosine > SIDEWAYS {
        Anchor::Start
    } else if cosine < -SIDEWAYS {
        Anchor::End
    } else {
        Anchor::Middle
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/fan/draw/wheel.rs"]
mod tests;
