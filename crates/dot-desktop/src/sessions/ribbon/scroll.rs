use crate::canvas::Rectangle;
use dot_transcript::opacity;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scroll {
    start: f32,
    end: f32,
    offset: f32,
    fade: f32,
    hidden: [bool; 2],
}

impl Scroll {
    pub(crate) fn of(
        [start, end]: [f32; 2],
        content: f32,
        active: Option<[f32; 2]>,
        fade: f32,
    ) -> Self {
        let room = (end - start).max(0.0);
        let overflow = (content - room).max(0.0);
        let offset = active.map_or(0.0, |[_, right]| (right - room).clamp(0.0, overflow));
        Self {
            start,
            end,
            offset,
            fade,
            hidden: [offset > 0.0, offset < overflow],
        }
    }

    pub(crate) fn x(&self, at: f32) -> f32 {
        (self.start + at - self.offset).round()
    }

    pub(crate) fn cut(&self, rectangle: &mut Rectangle) -> bool {
        let left = rectangle.left.max(self.start);
        let right = (rectangle.left + rectangle.width).min(self.end);
        if right <= left {
            return false;
        }
        let middle = f32::midpoint(left, right);
        let share = self.shown([middle, middle]);
        rectangle.left = left;
        rectangle.width = right - left;
        rectangle.color = rectangle.color.dimmed(opacity(f64::from(share)));
        true
    }

    pub(crate) fn shown(&self, [left, right]: [f32; 2]) -> f32 {
        if left < self.start || right > self.end {
            return 0.0;
        }
        let middle = f32::midpoint(left, right);
        let [hidden_before, hidden_after] = self.hidden;
        let before = if hidden_before {
            (middle - self.start) / self.fade
        } else {
            1.0
        };
        let after = if hidden_after {
            (self.end - middle) / self.fade
        } else {
            1.0
        };
        before.min(after).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sessions/ribbon/scroll.rs"]
mod tests;
