use std::time::{Duration, Instant};

use dot_api::{Effort, Text, Translator};

use crate::canvas::{Layout, Paint, Pane, Rectangle, TextSize};
use crate::conversation::instrument::Reading;
use crate::conversation::instrument::cluster::{Grid, VALUE_COLUMNS, share};
use crate::conversation::stage::Stage;
use dot_transcript::{Ink, Line, Motion, Placed, Span, columns, opacity, to_f32};

const ARRIVAL: Motion = Motion::landing(Duration::from_millis(360));
const ARRIVAL_RISE: f32 = 5.0;
const LABEL_INK: Ink = Ink::Secondary;
const VALUE_INK: Ink = Ink::Full;
const BRAILLE_FIRST: u32 = 0x2800;
const BRAILLE_DOTS: [(u8, [u8; 2]); 8] = [
    (0x01, [0, 0]),
    (0x02, [0, 1]),
    (0x04, [0, 2]),
    (0x08, [1, 0]),
    (0x10, [1, 1]),
    (0x20, [1, 2]),
    (0x40, [0, 3]),
    (0x80, [1, 3]),
];
const BRAILLE_WIDE: f32 = 3.0;
const GLYPH_HIGH: f32 = 7.0;
const DOT_PITCH: f32 = 2.0;
const RIGHT_MARGIN: f32 = 1.0;
const RING_SHARE: f32 = 0.6;
const HALF: f32 = 0.5;
const READS: &str = "⠁⠂⠄⡀⢀⠠⠐⠈";
const THINKS: &str = "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏";
const COMPARES: &str = "◐◓◑◒";
const WRITES: &str = "⣀⣄⣤⣦⣶⣷⣿⣷⣶⣦⣤⣄";
const PHASES: [Phase; 4] = [
    Phase::new(0.2, Text::ThinkingReads, READS, 90),
    Phase::new(0.55, Text::ThinkingThinks, THINKS, 80),
    Phase::new(0.8, Text::ThinkingCompares, COMPARES, 140),
    Phase::new(1.0, Text::ThinkingWrites, WRITES, 70),
];
const OVERTIME: Phase = Phase::new(f64::INFINITY, Text::ThinkingThinks, THINKS, 80);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Phase {
    until: f64,
    label: Text,
    frames: &'static str,
    step: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Thinking {
    phase: Phase,
    began: Instant,
    frame: char,
    next: Instant,
}

impl Phase {
    const fn new(until: f64, label: Text, frames: &'static str, step: u64) -> Self {
        Self {
            until,
            label,
            frames,
            step: Duration::from_millis(step),
        }
    }
}

impl Thinking {
    pub(crate) fn at(since: Instant, effort: Option<Effort>, now: Instant) -> Self {
        let budget = budget(effort);
        let elapsed = now.saturating_duration_since(since);
        let (phase, started) = phase_at(elapsed.as_secs_f64() / budget.as_secs_f64());
        let steps = elapsed.as_millis() / phase.step.as_millis();
        let frames: Vec<char> = phase.frames.chars().collect();
        let count = u128::try_from(frames.len()).unwrap_or(1);
        let frame = usize::try_from(steps % count).unwrap_or(0);
        let next_step = phase
            .step
            .saturating_mul(u32::try_from(steps + 1).unwrap_or(u32::MAX));
        let phase_ends = phase.until.is_finite().then(|| budget.mul_f64(phase.until));
        let next = phase_ends.map_or(next_step, |ends| ends.min(next_step));
        Self {
            phase,
            began: since + budget.mul_f64(started),
            frame: frames.get(frame).copied().unwrap_or_default(),
            next: (since + next).max(now + Duration::from_millis(1)),
        }
    }

    pub(crate) const fn next_change(&self) -> Instant {
        self.next
    }

    pub(crate) fn is_arriving(&self, now: Instant) -> bool {
        ARRIVAL.lasts(now.saturating_duration_since(self.began))
    }

    pub(crate) fn drawn(
        &self,
        (reading, grid, rows_above): (&Reading, &Grid, f32),
        (stage, layout): (&Stage, &Layout),
        now: Instant,
        translator: &impl Translator,
    ) -> (Pane, Vec<Rectangle>) {
        let arrived = ARRIVAL
            .eased(now.saturating_duration_since(self.began))
            .unwrap_or(1.0);
        let rise = stage.exact_points(ARRIVAL_RISE) * to_f32(1.0 - arrived);
        let row_top = (grid.first_top + grid.row * rows_above + rise).round();
        let faded = share(reading.alpha) * arrived;

        let label = translator.translate(self.phase.label);
        let advance = layout.advance_of(TextSize::Small);
        let label_left = grid.label_right - cells(columns(&label)) * advance;
        let pane = Pane {
            left: label_left,
            size: TextSize::Small,
            top: 0.0,
            bottom: stage.floor,
            lines: vec![Placed {
                top: layout.text_top(TextSize::Small, row_top, grid.row),
                line: Line::new(0, vec![Span::new(label.as_ref(), LABEL_INK)]).faded(faded),
                clip: None,
            }],
        };

        let dot = layout.icon_dot();
        let value_right = grid.value_left + cells(VALUE_COLUMNS) * advance;
        let glyph = [
            value_right - dot * RIGHT_MARGIN,
            (row_top + (grid.row - dot * GLYPH_HIGH) * HALF).round(),
        ];
        let colour = Paint::shaded(VALUE_INK, reading.heat, opacity(faded));
        let marks = spinner(self.frame, glyph, dot, colour)
            .into_iter()
            .filter(|mark| mark.top + mark.height <= stage.floor)
            .collect();
        (pane, marks)
    }
}

fn phase_at(progress: f64) -> (Phase, f64) {
    let mut started = 0.0;
    for phase in PHASES {
        if progress <= phase.until {
            return (phase, started);
        }
        started = phase.until;
    }
    (OVERTIME, started)
}

fn budget(effort: Option<Effort>) -> Duration {
    Duration::from_millis(match effort {
        Some(Effort::Low) => 1_800,
        Some(Effort::Medium) => 3_200,
        Some(Effort::High) | None => 4_800,
        Some(Effort::ExtraHigh) => 5_900,
        Some(Effort::Max) => 7_000,
    })
}

fn spinner(frame: char, [right, top]: [f32; 2], dot: f32, colour: Paint) -> Vec<Rectangle> {
    let Some(bits) = u32::from(frame)
        .checked_sub(BRAILLE_FIRST)
        .and_then(|bits| u8::try_from(bits).ok())
    else {
        return half_disc(frame, [right, top], dot, colour);
    };
    let left = right - dot * BRAILLE_WIDE;
    BRAILLE_DOTS
        .iter()
        .filter(|(bit, _)| bits & bit != 0)
        .map(|&(_, [column, row])| Rectangle {
            left: (left + f32::from(column) * DOT_PITCH * dot).round(),
            top: (top + f32::from(row) * DOT_PITCH * dot).round(),
            width: dot,
            height: dot,
            color: colour,
        })
        .collect()
}

fn half_disc(frame: char, [right, top]: [f32; 2], dot: f32, colour: Paint) -> Vec<Rectangle> {
    let side = dot * GLYPH_HIGH;
    let radius = side * HALF;
    let centre = [right - radius, top + radius];
    let ring = (dot * RING_SHARE).round().max(1.0);
    let filled = |dx: f32, dy: f32| match frame {
        '◐' => dx < 0.0,
        '◓' => dy < 0.0,
        '◑' => dx > 0.0,
        _ => dy > 0.0,
    };
    let mut drawn = Vec::new();
    for row in 0..pixels(side) {
        let y = top.floor() + f32::from(row);
        for column in 0..pixels(side) {
            let x = (right - side).floor() + f32::from(column);
            let [dx, dy] = [x + HALF - centre[0], y + HALF - centre[1]];
            let distance = dx.hypot(dy);
            let inside = (radius + HALF - distance).clamp(0.0, 1.0);
            let hollow = (radius - ring + HALF - distance).clamp(0.0, 1.0);
            let coverage = if filled(dx, dy) {
                inside
            } else {
                inside - hollow
            };
            if coverage <= 0.0 {
                continue;
            }
            drawn.push(Rectangle {
                left: x,
                top: y,
                width: 1.0,
                height: 1.0,
                color: colour.dimmed(opacity(f64::from(coverage))),
            });
        }
    }
    drawn
}

fn cells(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}

fn pixels(side: f32) -> u16 {
    u16::try_from(dot_transcript::index(f64::from(side.ceil()) + 1.0)).unwrap_or(0)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/conversation/instrument/thinking.rs"]
mod tests;
