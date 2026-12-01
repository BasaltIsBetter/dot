mod pointer;

use crate::canvas::mark::shape::Paint;

pub(crate) use self::pointer::Pointer;

const MARGIN: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Figure {
    pub(crate) outline: Outline,
    pub(crate) color: Paint,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Outline {
    Ring(Ring),
    Disc {
        centre: [f32; 2],
        radius: f32,
    },
    Segment {
        from: [f32; 2],
        to: [f32; 2],
        width: f32,
    },
    Plate {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ring {
    pub(crate) centre: [f32; 2],
    pub(crate) radius: f32,
    pub(crate) width: f32,
    pub(crate) arc: Option<Arc>,
    pub(crate) dash: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Arc {
    pub(crate) middle: f32,
    pub(crate) half: f32,
}

impl Figure {
    pub(crate) const fn new(outline: Outline, color: Paint) -> Self {
        Self { outline, color }
    }

    pub(crate) fn faded(self, alpha: u8) -> Self {
        Self {
            color: self.color.faded(alpha),
            ..self
        }
    }
}

impl Ring {
    pub(crate) const fn whole(centre: [f32; 2], radius: f32, width: f32) -> Self {
        Self {
            centre,
            radius,
            width,
            arc: None,
            dash: None,
        }
    }
}

impl Outline {
    pub(crate) fn bounds(&self) -> [f32; 4] {
        let [left, top, right, bottom] = match *self {
            Self::Ring(ring) => around(ring.centre, ring.radius + ring.width / 2.0),
            Self::Disc { centre, radius } => around(centre, radius),
            Self::Segment { from, to, width } => {
                let half = width / 2.0;
                [
                    from[0].min(to[0]) - half,
                    from[1].min(to[1]) - half,
                    from[0].max(to[0]) + half,
                    from[1].max(to[1]) + half,
                ]
            }
            Self::Plate {
                left,
                top,
                right,
                bottom,
            } => [left, top, right, bottom],
        };
        [left - MARGIN, top - MARGIN, right + MARGIN, bottom + MARGIN]
    }
}

fn around([x, y]: [f32; 2], reach: f32) -> [f32; 4] {
    [x - reach, y - reach, x + reach, y + reach]
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/canvas/mark/figure/mod.rs"]
mod tests;
