use std::time::{Duration, Instant};

use dot_transcript::{
    Ink, Line, Placed, Span, columns, heat_after, index, rows, to_f32, truncated,
};

use crate::canvas::{Layout, Pane, TextSize};
use crate::conversation::flow::loaded::{Glow, Pin, Spot};
use crate::conversation::flow::{Conversation, revealed};
use crate::conversation::stage::Stage;

pub(super) const COOLING: Duration = Duration::from_millis(1_200);
const GLYPH: &str = "◇ ";
const LEFT_OF_THE_COLUMN: f32 = 24.0;
const FROM_THE_EDGE: f32 = 16.0;
const ABOVE_THE_READING_LINE: f32 = 41.0;
const BELOW_THE_INSTRUMENT: f32 = 8.0;
const WAITING_INK: Ink = Ink::Receding;
const PINNED_INK: Ink = Ink::Secondary;

struct Shape<'a> {
    stage: &'a Stage,
    instrument: Option<[f32; 2]>,
}

impl Conversation {
    pub(in crate::conversation::flow) fn loaded_pane(
        &self,
        (stage, layout): (&Stage, &Layout),
        instrument: Option<[f32; 2]>,
        now: Instant,
    ) -> Option<Pane> {
        stage.gutter?;
        let pins = self.loaded.pins(self.transcript.is_live());
        if pins.is_empty() {
            return None;
        }
        let shape = Shape { stage, instrument };
        let advance = layout.advance_of(TextSize::Small);
        let right = stage.column[0] - stage.points(LEFT_OF_THE_COLUMN);
        let room = index(f64::from(
            ((right - stage.points(FROM_THE_EDGE)) / advance).floor(),
        ));
        let longest_name = room.saturating_sub(columns(GLYPH));

        let placed: Vec<(f32, Line, usize)> = pins
            .iter()
            .filter_map(|pin| {
                let top = shape.top_of(pin.spot)?;
                let line = line_of(pin, longest_name, now);
                let width = line.spans.iter().map(Span::columns).sum();
                Some((top, line, width))
            })
            .collect();
        let widest = placed.iter().map(|&(_, _, width)| width).max()?;
        let lines = placed
            .into_iter()
            .map(|(top, mut line, width)| {
                line.indent = u16::try_from(widest - width).unwrap_or(u16::MAX);
                Placed {
                    top: layout.text_top(TextSize::Small, top, stage.row),
                    line,
                    clip: None,
                }
            })
            .collect();
        Some(Pane {
            left: right - to_f32(rows(widest)) * advance,
            size: TextSize::Small,
            top: 0.0,
            bottom: stage.floor,
            lines,
        })
    }
}

impl Shape<'_> {
    fn top_of(&self, spot: Spot) -> Option<f32> {
        let stage = self.stage;
        let top = match spot {
            Spot::Waiting { place, of } => {
                let above = to_f32(rows(of - place)) * stage.row;
                stage.centre - stage.points(ABOVE_THE_READING_LINE) - above
            }
            Spot::Pinned { place } => {
                let below = self.instrument.map_or(
                    stage.centre + stage.points(ABOVE_THE_READING_LINE),
                    |[_, lower]| lower + stage.points(BELOW_THE_INSTRUMENT),
                );
                below + to_f32(rows(place)) * stage.row
            }
        };
        let bottom = top + stage.row;
        let in_view = top >= 0.0 && bottom <= stage.floor;
        let under_the_instrument = self
            .instrument
            .is_some_and(|[upper, lower]| top < lower && bottom > upper);
        (in_view && !under_the_instrument).then_some(top)
    }
}

fn line_of(pin: &Pin<'_>, longest_name: usize, now: Instant) -> Line {
    let glyph = match pin.glow {
        Glow::Rest => Span::new(GLYPH, WAITING_INK),
        Glow::Live => Span::new(GLYPH, Ink::Live),
        Glow::Landed(landed) => {
            let heat = heat_after(now.saturating_duration_since(landed), COOLING);
            Span::new(GLYPH, Ink::Full).heated(heat)
        }
    };
    let ink = match pin.spot {
        Spot::Waiting { .. } => WAITING_INK,
        Spot::Pinned { .. } => PINNED_INK,
    };
    let name = truncated(&revealed(pin.name), longest_name);
    Line::new(0, vec![glyph, Span::new(name, ink)])
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/loaded/draw.rs"]
mod tests;
