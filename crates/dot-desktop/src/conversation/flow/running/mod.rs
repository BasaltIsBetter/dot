mod lane;
mod marker;

use std::time::{Duration, Instant};

use dot_api::{LIVE_OUTPUT_LINES, Text, Translator};

use crate::canvas::{Layout, Pane, Rectangle, Silhouette, TextSize};
use crate::conversation::flow::Conversation;
use crate::conversation::flow::reveal::revealed;
use crate::conversation::stage::Stage;
use dot_transcript::{
    Agent, Glyph, Ink, Line, Placed, Span, TEXT_INDENT, columns, index, truncated,
};

use self::lane::lane;
pub(super) use self::marker::Marker;

const OUTPUT_INDENT: &str = "  ";
const ROW_OPENS_EVERY: Duration = Duration::from_millis(100);
const AGENTS_INDENT: u16 = TEXT_INDENT + 4;

#[derive(Clone, Copy, Debug)]
pub(super) enum RunningRow<'a> {
    Gap,
    Command(&'a str),
    Output(&'a str),
    Agents(u64),
    Lane(&'a str, &'a Agent),
}

#[derive(Debug)]
pub(super) struct RunningScene {
    pub(super) regular: Vec<Placed>,
    pub(super) small: [Pane; 2],
    pub(super) marks: Vec<Rectangle>,
}

impl Conversation {
    pub(super) fn running_rows(&self, now: Instant) -> Vec<RunningRow<'_>> {
        let mut rows = Vec::new();
        let spaced_from_above = self.transcript.end_row() > 0;
        for running in self.transcript.running() {
            if running.tool.glyph != Glyph::Command {
                continue;
            }
            if rows.is_empty() && spaced_from_above {
                rows.push(RunningRow::Gap);
            }
            rows.push(RunningRow::Command(&running.tool.label));
            let shown = running.output.len().min(LIVE_OUTPUT_LINES);
            let last = &running.output[running.output.len() - shown..];
            let opened = rows_open(now.saturating_duration_since(running.started));
            rows.extend(
                (0..opened).map(|row| RunningRow::Output(last.get(row).map_or("", String::as_str))),
            );
        }
        let working: Vec<(&str, &Agent)> = self.agents.working().collect();
        if !working.is_empty() {
            let count = u64::try_from(working.len()).unwrap_or(u64::MAX);
            rows.push(RunningRow::Gap);
            rows.push(RunningRow::Agents(count));
            rows.extend(
                working
                    .into_iter()
                    .map(|(id, agent)| RunningRow::Lane(id, agent)),
            );
        }
        rows
    }

    pub(super) fn running_scene(
        &self,
        (stage, layout): (&Stage, &Layout),
        top_of: impl Fn(usize) -> f32,
        silhouette: &Silhouette,
        now: Instant,
        translator: &impl Translator,
    ) -> RunningScene {
        let mut regular = Vec::new();
        let mut output = Vec::new();
        let mut rates = Vec::new();
        let mut marks = Vec::new();
        let [column_left, _] = stage.column;
        let text_left = layout.x(TEXT_INDENT);
        let regular_room = room(column_left, (stage, layout), TextSize::Regular);
        let output_room =
            room(text_left, (stage, layout), TextSize::Small).saturating_sub(OUTPUT_INDENT.len());

        for (row, running) in self.running_rows(now).into_iter().enumerate() {
            let row_top = top_of(row);
            let text_top = layout.text_top(TextSize::Regular, row_top, stage.row);
            match running {
                RunningRow::Gap => {}
                RunningRow::Command(label) => {
                    let text = format!("{} {label}", Glyph::Command.mark());
                    regular.push(live(&text, (TEXT_INDENT, regular_room), text_top));
                }
                RunningRow::Agents(count) => {
                    let text = format!(
                        "{} {}",
                        Glyph::Agents.mark(),
                        translator.count(Text::AgentsAtWork, count)
                    );
                    regular.push(live(&text, (AGENTS_INDENT, regular_room), text_top));
                }
                RunningRow::Output(text) => {
                    let shown =
                        format!("{OUTPUT_INDENT}{}", truncated(&revealed(text), output_room));
                    output.push(Placed {
                        top: layout.text_top(TextSize::Small, row_top, stage.row),
                        line: Line::new(0, vec![Span::new(shown, Ink::Secondary)]),
                        clip: None,
                    });
                }
                RunningRow::Lane(_, agent) => {
                    let drawn = lane(
                        agent,
                        (AGENTS_INDENT, row_top),
                        (stage, layout),
                        (silhouette, self.colours.tool),
                        now,
                        translator,
                    );
                    regular.push(drawn.text);
                    rates.push(drawn.rate);
                    marks.extend(drawn.spark);
                    marks.extend(drawn.figure);
                }
            }
        }

        RunningScene {
            regular,
            small: [
                small_pane(text_left, output, stage),
                small_pane(column_left, rates, stage),
            ],
            marks,
        }
    }

    pub(super) fn lane_at(&self, row: usize, now: Instant) -> Option<&str> {
        match self.running_rows(now).get(row)? {
            RunningRow::Lane(id, _) => Some(id),
            _ => None,
        }
    }

    pub(super) fn curtain_opens_a_row_at(&self, now: Instant) -> Option<Instant> {
        self.transcript
            .running()
            .filter(|running| running.tool.glyph == Glyph::Command)
            .filter_map(|running| {
                let opened = rows_open(now.saturating_duration_since(running.started));
                let next = u32::try_from(opened + 1).ok()?;
                (opened < LIVE_OUTPUT_LINES).then(|| running.started + ROW_OPENS_EVERY * next)
            })
            .min()
    }
}

fn rows_open(elapsed: Duration) -> usize {
    let steps = elapsed.as_millis() / ROW_OPENS_EVERY.as_millis();
    usize::try_from(steps).map_or(LIVE_OUTPUT_LINES, |steps| steps.min(LIVE_OUTPUT_LINES))
}

fn room(left: f32, (stage, layout): (&Stage, &Layout), size: TextSize) -> usize {
    let [_, right] = stage.column;
    index(f64::from((right - left) / layout.advance_of(size)))
}

fn small_pane(left: f32, lines: Vec<Placed>, stage: &Stage) -> Pane {
    Pane {
        left,
        size: TextSize::Small,
        top: 0.0,
        bottom: stage.floor,
        lines,
    }
}

fn live(text: &str, (indent, room): (u16, usize), row_top: f32) -> Placed {
    let room = room.saturating_sub(usize::from(indent));
    Placed {
        top: row_top,
        line: Line::new(indent, vec![Span::new(truncated(text, room), Ink::Live)]),
        clip: None,
    }
}

pub(super) fn columns_of(text: &str) -> u16 {
    u16::try_from(columns(text)).unwrap_or(u16::MAX)
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/running/mod.rs"]
pub(crate) mod tests;
