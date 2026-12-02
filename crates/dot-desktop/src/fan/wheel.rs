use dot_api::Text;

pub(crate) const DEAD_ZONE: f32 = 24.0;
pub(crate) const LABEL_RADIUS: f32 = 60.0;
pub(crate) const GATE: f32 = 96.0;
const SECTOR_HALF_DEGREES: f32 = 45.0;
const ARC_HALF_DEGREES: f32 = 38.0;
const ARC_GAP_DEGREES: f32 = 4.0;
const HALF_TURN_DEGREES: f32 = 180.0;
const TURN_DEGREES: f32 = 360.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Clear,
    Effort,
    Model,
    Skills,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sector {
    pub(crate) choice: Choice,
    pub(crate) degrees: f32,
    pub(crate) refusal: Option<Text>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Aim {
    pub(crate) distance: f32,
    pub(crate) sector: Option<usize>,
    pub(crate) passed: bool,
}

impl Choice {
    pub(crate) const fn glyph(self) -> &'static str {
        match self {
            Self::Clear => "⌫",
            Self::Effort => "◇",
            Self::Model => "◆",
            Self::Skills => "◈",
        }
    }

    pub(crate) const fn label(self) -> Text {
        match self {
            Self::Clear => Text::FanClear,
            Self::Effort => Text::FanEffort,
            Self::Model => Text::FanModel,
            Self::Skills => Text::FanSkills,
        }
    }

    const fn degrees(self) -> f32 {
        match self {
            Self::Clear => -90.0,
            Self::Effort => 60.0,
            Self::Model => 120.0,
            Self::Skills => 180.0,
        }
    }
}

pub(crate) fn sectors(clearing: Option<Text>) -> [Sector; 4] {
    [Choice::Clear, Choice::Effort, Choice::Model, Choice::Skills].map(|choice| Sector {
        choice,
        degrees: choice.degrees(),
        refusal: clearing.filter(|_| choice == Choice::Clear),
    })
}

pub(crate) fn aim(sectors: &[Sector], origin: [f32; 2], hand: [f32; 2], scale: f32) -> Aim {
    let [across, down] = [hand[0] - origin[0], hand[1] - origin[1]];
    let distance = across.hypot(down);
    let degrees = down.atan2(across).to_degrees();
    let away = |index: usize| gap(sectors[index].degrees, degrees);
    let sector = (0..sectors.len())
        .min_by(|&first, &second| away(first).total_cmp(&away(second)))
        .filter(|&index| distance >= DEAD_ZONE * scale && away(index) <= SECTOR_HALF_DEGREES);
    let passed =
        distance >= GATE * scale && sector.is_some_and(|index| sectors[index].refusal.is_none());
    Aim {
        distance,
        sector,
        passed,
    }
}

pub(crate) fn arc_half_degrees(sectors: &[Sector], index: usize) -> f32 {
    let own = sectors[index].degrees;
    let closest = sectors
        .iter()
        .enumerate()
        .filter(|&(other, _)| other != index)
        .map(|(_, other)| gap(other.degrees, own))
        .fold(f32::INFINITY, f32::min);
    ARC_HALF_DEGREES.min(closest / 2.0 - ARC_GAP_DEGREES)
}

pub(crate) fn point_at([x, y]: [f32; 2], degrees: f32, radius: f32) -> [f32; 2] {
    let angle = degrees.to_radians();
    [
        angle.cos().mul_add(radius, x),
        angle.sin().mul_add(radius, y),
    ]
}

fn gap(first: f32, second: f32) -> f32 {
    ((first - second + TURN_DEGREES + HALF_TURN_DEGREES).rem_euclid(TURN_DEGREES)
        - HALF_TURN_DEGREES)
        .abs()
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/fan/wheel.rs"]
mod tests;
