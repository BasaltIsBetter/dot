use winit::dpi::PhysicalPosition;

use dot_transcript::{Ink, to_f32};

use crate::canvas::mark::figure::{Figure, Outline, Ring};
use crate::canvas::mark::shape::Paint;

const RADIUS: f32 = 7.5;
const STROKE: f32 = 1.0;
const RESTING_INK: Ink = Ink::Secondary;
const LIVE_INK: Ink = Ink::Live;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pointer {
    centre: [f32; 2],
    scale: f32,
    live: bool,
}

impl Pointer {
    pub(crate) fn at(position: PhysicalPosition<f64>, scale: f32, live: bool) -> Self {
        Self {
            centre: [to_f32(position.x), to_f32(position.y)],
            scale,
            live,
        }
    }

    pub(crate) fn figure(&self) -> Figure {
        let ink = if self.live { LIVE_INK } else { RESTING_INK };
        let ring = Ring::whole(self.centre, RADIUS * self.scale, STROKE * self.scale);
        Figure::new(Outline::Ring(ring), Paint::ink(ink))
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/canvas/mark/figure/pointer.rs"]
mod tests;
