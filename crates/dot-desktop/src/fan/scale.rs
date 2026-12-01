use dot_api::{Effort, Model};
use dot_transcript::index;

const MODEL_STEP: f32 = 110.0;
const EFFORT_STEP: f32 = 34.0;
const EDGE: f32 = 80.0;
const ACROSS: usize = 0;
const DOWN: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dial {
    Model,
    Effort,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scale {
    pub(crate) dial: Dial,
    pub(crate) start: [f32; 2],
    pub(crate) step: f32,
    pub(crate) current: usize,
}

impl Dial {
    pub(crate) const fn count(self) -> usize {
        match self {
            Self::Model => Model::ALL.len(),
            Self::Effort => Effort::ALL.len(),
        }
    }

    pub(crate) const fn is_across(self) -> bool {
        matches!(self, Self::Model)
    }

    const fn axis(self) -> usize {
        if self.is_across() { ACROSS } else { DOWN }
    }
}

impl Scale {
    pub(crate) fn open(
        dial: Dial,
        at: [f32; 2],
        current: usize,
        (room, scale): ([f32; 2], f32),
    ) -> Self {
        let step = scale
            * match dial {
                Dial::Model => MODEL_STEP,
                Dial::Effort => EFFORT_STEP,
            };
        let mut placed = Self {
            dial,
            start: at,
            step,
            current,
        };
        let axis = dial.axis();
        let span = placed.span();
        let edge = EDGE * scale;
        let wanted = at[axis] - float(placed.visual_of(current)) * step;
        placed.start[axis] = wanted.min(room[axis] - edge - span).max(edge);
        placed
    }

    pub(crate) fn visual_of(&self, value: usize) -> usize {
        if self.dial.is_across() {
            value
        } else {
            self.last().saturating_sub(value)
        }
    }

    pub(crate) fn point(&self, visual: usize) -> [f32; 2] {
        let mut point = self.start;
        point[self.dial.axis()] += float(visual) * self.step;
        point
    }

    pub(crate) fn picked(&self, hand: [f32; 2]) -> usize {
        let axis = self.dial.axis();
        let along = ((hand[axis] - self.start[axis]) / self.step).round();
        let visual = index(f64::from(along)).min(self.last());
        self.visual_of(visual)
    }

    pub(crate) fn end(&self) -> [f32; 2] {
        self.point(self.last())
    }

    fn span(&self) -> f32 {
        float(self.last()) * self.step
    }

    const fn last(&self) -> usize {
        self.dial.count() - 1
    }
}

pub(crate) fn float(count: usize) -> f32 {
    u16::try_from(count).map_or(f32::from(u16::MAX), f32::from)
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/fan/scale.rs"]
mod tests;
