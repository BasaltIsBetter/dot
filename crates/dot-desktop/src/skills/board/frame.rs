use crate::canvas::Layout;
use crate::skills::board::Area;

const TOP: f32 = 88.0;
const BOTTOM: f32 = 132.0;
const EDGE: f32 = 80.0;
const COMPACT_EDGE: f32 = 28.0;
const SIDE: f32 = 140.0;
const LIST_WIDTH: f32 = 320.0;
const LIST_GAP: f32 = 40.0;
const NARROWEST_LIST: f32 = 120.0;
const GAUGE_GAP: f32 = 10.0;
const GAUGE: f32 = 6.0;
const SMALLEST_MAP: f32 = 160.0;
const SHORTEST_MAP: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    pub(crate) scale: f32,
    pub(crate) whole: Area,
    pub(crate) map: Area,
    pub(crate) gauge: Area,
    pub(crate) list: [f32; 2],
}

impl Frame {
    pub(crate) fn of(layout: &Layout) -> Self {
        let scale = layout.scale();
        let points = |value: f32| value * scale;
        let edge = if layout.is_compact() {
            COMPACT_EDGE
        } else {
            EDGE
        };
        let left = points(edge).max(layout.x(0) - points(SIDE));
        let widest_right = layout.width() - points(edge / 2.0 + LIST_WIDTH + LIST_GAP);
        let right = widest_right.max(left + points(SMALLEST_MAP));
        let top = points(TOP);
        let bottom = (layout.height() - points(BOTTOM)).max(top + points(SHORTEST_MAP));
        let whole = Area {
            left,
            top,
            width: right - left,
            height: bottom - top,
        };
        let list_left = right + points(LIST_GAP);
        let list_right =
            (layout.width() - points(edge / 2.0)).max(list_left + points(NARROWEST_LIST));
        Self {
            scale,
            whole,
            map: Area {
                width: whole.width - points(GAUGE_GAP + GAUGE),
                ..whole
            },
            gauge: Area {
                left: right - points(GAUGE),
                width: points(GAUGE),
                ..whole
            },
            list: [list_left, list_right],
        }
    }

    pub(crate) fn points(&self, value: f32) -> f32 {
        value * self.scale
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/board/frame.rs"]
mod tests;
