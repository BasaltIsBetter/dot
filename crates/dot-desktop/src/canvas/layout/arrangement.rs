use crate::canvas::layout::Room;

const COMPACT_BELOW: [f32; 2] = [640.0, 480.0];
const COMPACT_RESERVE: f32 = 14.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Arrangement {
    pub(crate) room: Room,
    pub(crate) compact: bool,
    pub(crate) ribbon: bool,
}

impl Arrangement {
    pub(crate) fn of([width, height]: [f32; 2], rail: bool) -> Self {
        let [narrowest, lowest] = COMPACT_BELOW;
        let compact = width < narrowest || height < lowest;
        let room = if compact {
            Room::Narrow
        } else {
            Room::of(width, rail)
        };
        Self {
            room,
            compact,
            ribbon: rail && !room.has_rail(),
        }
    }

    pub(crate) const fn reserves(self) -> [f32; 2] {
        if self.compact {
            return [COMPACT_RESERVE; 2];
        }
        self.room.reserves()
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/canvas/layout/arrangement.rs"]
mod tests;
