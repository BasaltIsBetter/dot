mod draw;
mod scale;
mod wheel;

use std::time::{Duration, Instant};

use dot_api::{Effort, Model, Text};

pub(crate) use self::draw::Look;
pub(crate) use self::scale::float;
use self::scale::{Dial, Scale};
use self::wheel::{Aim, Choice, DEAD_ZONE, Sector, aim, sectors};

pub(crate) const FADE: Duration = Duration::from_millis(120);
const RESTING_CONTENT: f64 = 0.3;
const FORGOTTEN_CONTENT: f64 = 0.15;
const BEHIND_A_SCALE: f64 = 0.06;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fan {
    origin: [f32; 2],
    hand: [f32; 2],
    opened_at: Instant,
    sticky: bool,
    room: [f32; 2],
    scale: f32,
    sectors: [Sector; 4],
    tuning: [usize; 2],
    menu: Option<(Scale, Instant)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Opening {
    pub(crate) at: [f32; 2],
    pub(crate) room: [f32; 2],
    pub(crate) scale: f32,
    pub(crate) model: Model,
    pub(crate) effort: Effort,
    pub(crate) clearing: Option<Text>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Kept,
    Closed,
    Clear,
    Model(Model),
    Effort(Effort),
    Skills,
}

impl Fan {
    pub(crate) fn open(opening: Opening, now: Instant) -> Self {
        let model = Model::ALL.iter().position(|model| *model == opening.model);
        let effort = Effort::ALL
            .iter()
            .position(|effort| *effort == opening.effort);
        Self {
            origin: opening.at,
            hand: opening.at,
            opened_at: now,
            sticky: false,
            room: opening.room,
            scale: opening.scale,
            sectors: sectors(opening.clearing),
            tuning: [model.unwrap_or_default(), effort.unwrap_or_default()],
            menu: None,
        }
    }

    pub(crate) fn move_to(&mut self, hand: [f32; 2], now: Instant) -> Outcome {
        self.hand = hand;
        if self.menu.is_some() {
            return Outcome::Kept;
        }
        let aim = self.aim();
        let passed = aim
            .sector
            .filter(|_| aim.passed)
            .map(|index| self.sectors[index].choice);
        let dial = match passed {
            Some(Choice::Skills) => return Outcome::Skills,
            Some(Choice::Effort) => Dial::Effort,
            Some(Choice::Model) => Dial::Model,
            Some(Choice::Clear) | None => return Outcome::Kept,
        };
        let current = self.tuning[usize::from(dial == Dial::Effort)];
        let scale = Scale::open(dial, hand, current, (self.room, self.scale));
        self.menu = Some((scale, now));
        Outcome::Kept
    }

    pub(crate) fn release(&mut self) -> Outcome {
        if self.sticky {
            return Outcome::Kept;
        }
        if self.menu.is_none() && self.aim().distance < DEAD_ZONE * self.scale {
            self.sticky = true;
            return Outcome::Kept;
        }
        self.commit()
    }

    pub(crate) fn press(&self) -> Outcome {
        if self.menu.is_none() && self.aim().distance < DEAD_ZONE * self.scale {
            return Outcome::Closed;
        }
        self.commit()
    }

    pub(crate) fn pointed(&self) -> Option<usize> {
        let aim = self.aim();
        aim.sector
            .filter(|_| self.menu.is_none() && aim.distance >= DEAD_ZONE * self.scale)
    }

    pub(crate) fn dialled(&self) -> Option<(usize, usize)> {
        self.menu
            .map(|(scale, _)| (scale.visual_of(scale.picked(self.hand)), scale.dial.count()))
    }

    pub(crate) const fn shows_a_scale(&self) -> bool {
        self.menu.is_some()
    }

    pub(crate) fn is_moving(&self, now: Instant) -> bool {
        let since = |at: Instant| now.saturating_duration_since(at) < FADE;
        since(self.opened_at) || self.menu.is_some_and(|(_, at)| since(at))
    }

    pub(crate) fn content_share(&self, now: Instant) -> f64 {
        if let Some((_, at)) = self.menu {
            let progress = now.saturating_duration_since(at).as_secs_f64() / FADE.as_secs_f64();
            return (BEHIND_A_SCALE - RESTING_CONTENT).mul_add(progress.min(1.0), RESTING_CONTENT);
        }
        if self.is_clearing() {
            FORGOTTEN_CONTENT
        } else {
            RESTING_CONTENT
        }
    }

    fn aim(&self) -> Aim {
        aim(&self.sectors, self.origin, self.hand, self.scale)
    }

    pub(crate) fn is_clearing(&self) -> bool {
        let aim = self.aim();
        aim.passed
            && aim
                .sector
                .is_some_and(|index| self.sectors[index].choice == Choice::Clear)
    }

    fn commit(&self) -> Outcome {
        if let Some((scale, _)) = self.menu {
            let picked = scale.picked(self.hand);
            if picked == scale.current {
                return Outcome::Closed;
            }
            return match scale.dial {
                Dial::Model => Model::ALL
                    .get(picked)
                    .map_or(Outcome::Closed, |&model| Outcome::Model(model)),
                Dial::Effort => Effort::ALL
                    .get(picked)
                    .map_or(Outcome::Closed, |&effort| Outcome::Effort(effort)),
            };
        }
        if self.is_clearing() {
            Outcome::Clear
        } else {
            Outcome::Closed
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/fan/mod.rs"]
mod tests;
