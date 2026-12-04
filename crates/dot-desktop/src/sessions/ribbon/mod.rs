mod item;
mod scroll;
mod state;

use std::time::Instant;

use crate::canvas::{Layout, Paint, Pane, Rectangle, TextSize};
use crate::conversation::{RIBBON_FADE, RIBBON_HEIGHT, Stage};
use crate::sessions::card::Card;
use crate::sessions::rail::Hit;
use crate::shell::TITLE_BAR_BUTTONS;
use dot_transcript::{Ink, OPAQUE, opacity};

use self::item::{Item, LIT_GROUND, Look, rectangle};
use self::scroll::Scroll;

const PADDING: f32 = 16.0;
const COMPACT_PADDING: f32 = 12.0;
const ITEM_HEIGHT: f32 = 20.0;
const ITEM_GAP: f32 = 2.0;
const PLUS: f32 = 20.0;
const PLUS_ARM: f32 = 9.0;
const PLUS_INK: Ink = Ink::Receding;
const LIT_PLUS_INK: Ink = Ink::Full;
const EDGE_INK: Ink = Ink::Ground;

#[derive(Debug, Default)]
pub(crate) struct Ribbon {
    pub(crate) veils: Vec<Rectangle>,
    pub(crate) overlay: Vec<Pane>,
    pub(crate) pulses: bool,
    hits: Vec<([f32; 4], Hit)>,
    bottom: f32,
}

impl Ribbon {
    pub(crate) fn of(
        cards: &[Card],
        (stage, layout): (&Stage, &Layout),
        (hover, pulse): (Option<[f32; 2]>, u8),
        now: Instant,
    ) -> Option<Self> {
        if !layout.has_ribbon() {
            return None;
        }
        let bottom = stage.points(RIBBON_HEIGHT);
        let mut ribbon = Self {
            veils: ground(stage, bottom),
            bottom,
            ..Self::default()
        };
        let padding = stage.points(if layout.is_compact() {
            COMPACT_PADDING
        } else {
            PADDING
        });
        let start = padding.max(stage.points(TITLE_BAR_BUTTONS));
        let end = (stage.width - padding).max(start);

        let advance = layout.advance_of(TextSize::Small);
        let gap = stage.points(ITEM_GAP);
        let items: Vec<Item<'_>> = cards.iter().map(|card| Item::of(card, now)).collect();
        let mut spans = Vec::with_capacity(items.len());
        let mut at = 0.0;
        for item in &items {
            let width = item.width(stage, advance);
            spans.push([at, at + width]);
            at += width + gap;
        }
        let plus = stage.points(PLUS);
        let active = items.iter().position(|item| item.card.here);
        let scroll = Scroll::of(
            [start, end],
            at + plus,
            active.map(|index| spans[index]),
            stage.points(RIBBON_FADE),
        );

        let height = stage.points(ITEM_HEIGHT);
        let top = ((bottom - height) / 2.0).round();
        for (index, (item, [from, to])) in items.iter().zip(&spans).enumerate() {
            let bounds = [scroll.x(*from), top, (to - from).round(), height];
            let look = Look {
                hovered: is_over(hover, bounds, &scroll),
                pulse,
                bottom,
            };
            let drawn = item.draw(bounds, (stage, layout), look, &scroll);
            ribbon.veils.extend(drawn.veils);
            ribbon.overlay.extend(drawn.pane);
            ribbon.aim(bounds, Hit::Switch(index), &scroll);
            ribbon.pulses |= item.glyph.is_some_and(|glyph| glyph.pulses);
        }
        ribbon.plus(
            [scroll.x(at), ((bottom - plus) / 2.0).round(), plus, plus],
            (stage, hover),
            &scroll,
        );
        Some(ribbon)
    }

    pub(crate) fn covers(&self, [_, y]: [f32; 2]) -> bool {
        y < self.bottom
    }

    pub(crate) fn hit(&self, at: [f32; 2]) -> Option<Hit> {
        self.hits
            .iter()
            .find(|(bounds, _)| is_inside(*bounds, at))
            .map(|(_, hit)| *hit)
    }

    fn aim(&mut self, bounds: [f32; 4], hit: Hit, scroll: &Scroll) {
        let mut target = rectangle(bounds, Paint::ink(LIT_GROUND));
        if scroll.cut(&mut target) {
            let shown = [target.left, target.top, target.width, target.height];
            self.hits.push((shown, hit));
        }
    }

    fn plus(
        &mut self,
        bounds: [f32; 4],
        (stage, hover): (&Stage, Option<[f32; 2]>),
        scroll: &Scroll,
    ) {
        let [left, top, side, _] = bounds;
        let shown = scroll.shown([left, left + side]);
        if shown <= 0.0 {
            return;
        }
        let hovered = is_over(hover, bounds, scroll);
        let share = opacity(f64::from(shown));
        if hovered {
            let ground = Paint::ink(LIT_GROUND).dimmed(share);
            self.veils.push(rectangle(bounds, ground));
        }
        let ink = if hovered { LIT_PLUS_INK } else { PLUS_INK };
        let paint = Paint::ink(ink).dimmed(share);
        let arm = stage.points(PLUS_ARM);
        let line = Layout::HAIRLINE;
        let across = (left + (side - arm) / 2.0).round();
        let down = (top + (side - arm) / 2.0).round();
        let middle_x = (left + (side - line) / 2.0).round();
        let middle_y = (top + (side - line) / 2.0).round();
        self.veils
            .push(rectangle([across, middle_y, arm, line], paint));
        self.veils
            .push(rectangle([middle_x, down, line, arm], paint));
        self.aim(bounds, Hit::Open, scroll);
    }
}

fn ground(stage: &Stage, bottom: f32) -> Vec<Rectangle> {
    let edge = Layout::HAIRLINE;
    let mut veils = vec![
        rectangle([0.0, 0.0, stage.width, bottom], Paint::veil(OPAQUE)),
        rectangle(
            [0.0, bottom - edge, stage.width, edge],
            Paint::ink(EDGE_INK),
        ),
    ];
    let fade = stage.points(RIBBON_FADE);
    let steps = fade.max(0.0).round();
    let mut step = 0.0;
    while step < steps {
        let alpha = opacity(f64::from(1.0 - (step + 0.5) / fade));
        veils.push(rectangle(
            [0.0, bottom + step, stage.width, 1.0],
            Paint::veil(alpha),
        ));
        step += 1.0;
    }
    veils
}

fn is_over(hover: Option<[f32; 2]>, bounds: [f32; 4], scroll: &Scroll) -> bool {
    hover.is_some_and(|[x, y]| is_inside(bounds, [x, y]) && scroll.shown([x, x]) > 0.0)
}

fn is_inside([left, top, width, height]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    x >= left && x < left + width && y >= top && y < top + height
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sessions/ribbon/mod.rs"]
mod tests;
