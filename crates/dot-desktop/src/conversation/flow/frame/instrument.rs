use std::borrow::Cow;
use std::time::Instant;

use dot_api::Translator;

use crate::canvas::{Layout, Pane, Rectangle, Silhouette};
use crate::conversation::flow::Conversation;
use crate::conversation::instrument::{Cluster, Crew, CrewLook, Thinking};
use crate::conversation::stage::Stage;

const INSTRUMENT_ROWS: f32 = 3.0;

pub(super) struct Beside {
    pub(super) panes: Vec<Pane>,
    pub(super) marks: Vec<Rectangle>,
    pub(super) span: [f32; 2],
}

impl Conversation {
    pub(super) fn keep_the_silhouette(&mut self, layout: &Layout) {
        if !self.silhouette.is_at(layout.scale()) {
            self.silhouette = Silhouette::at(layout.scale());
        }
    }

    pub(super) fn silhouette_for(&self, layout: &Layout) -> Cow<'_, Silhouette> {
        if self.silhouette.is_at(layout.scale()) {
            return Cow::Borrowed(&self.silhouette);
        }
        Cow::Owned(Silhouette::at(layout.scale()))
    }

    pub(super) fn instrument_drawn(
        &self,
        band: &Rectangle,
        (stage, layout): (&Stage, &Layout),
        silhouette: &Silhouette,
        now: Instant,
        translator: &impl Translator,
    ) -> Option<Beside> {
        stage.gutter?;
        let reading = self.instrument.reading(now)?;
        let cluster = Cluster::of(&reading, band, stage, layout, translator);
        let mut panes = Vec::from(cluster.panes);
        let mut marks = cluster.marks;
        let mut rows = INSTRUMENT_ROWS;
        if let Some(thinking) = self.thinking(now) {
            let shown = (&reading, &cluster.grid, rows);
            let (pane, drawn) = thinking.drawn(shown, (stage, layout), now, translator);
            panes.push(pane);
            marks.extend(drawn);
            rows += 1.0;
        }
        if let Some(crew) = Crew::of(&self.agents, now) {
            let rows_above = rows;
            rows += 1.0;
            let look = CrewLook {
                silhouette,
                tool: self.colours.tool,
                states: self.colours.states,
                pulse: self.pulse.alpha(now),
            };
            let drawn = crew.drawn(
                (&reading, &cluster.grid, rows_above),
                (stage, layout),
                &look,
                translator,
            );
            panes.extend(drawn.panes);
            marks.extend(drawn.marks);
        }
        let grid = cluster.grid;
        Some(Beside {
            panes,
            marks,
            span: [grid.first_top, grid.first_top + grid.row * rows],
        })
    }

    pub(super) fn thinking(&self, now: Instant) -> Option<Thinking> {
        let since = self.thinking_since?;
        let quiet = !self.writing
            && self.transcript.is_live()
            && self.pause.is_none()
            && !self.puts_a_question()
            && self.agent_view.is_none()
            && !self.reader.is_reviewing()
            && self.transcript.running_tools().next().is_none();
        quiet.then(|| Thinking::at(since, self.effort, now))
    }

    pub(super) fn crew_is_cooling(&self, now: Instant) -> bool {
        Crew::is_cooling(&self.agents, now)
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/frame/instrument.rs"]
mod tests;
