mod board;
mod gesture;
mod stock;
mod view;

use std::time::{Duration, Instant};

use dot_api::{Skill, Text};
use dot_transcript::Motion;

use crate::sessions::SessionKey;

pub(crate) use self::board::{Board, Context};
pub(crate) use self::gesture::{Drag, Held, Outcome};
pub(crate) use self::stock::{Change, SessionSkills};

#[cfg(feature = "bench")]
pub(crate) fn read_catalog(skills: Vec<Skill>) -> usize {
    self::stock::Catalog::of(skills).entries().len()
}
pub(crate) use self::view::{Facts, Look, summary};

const FADE: Motion = Motion::landing(Duration::from_millis(120));
const COOLING: Duration = Duration::from_millis(450);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SkillsNews {
    pub(crate) key: SessionKey,
    pub(crate) read: Result<Vec<Skill>, Text>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SkillsPage {
    opened_at: Option<Instant>,
    filter: String,
    index: usize,
    scroll: usize,
    drag: Option<Drag>,
    flashes: Vec<(String, Instant)>,
    starred: Vec<(String, Instant)>,
    wheeled: f32,
}

impl SkillsPage {
    pub(crate) fn is_dragging(&self) -> bool {
        self.drag.as_ref().is_some_and(|drag| drag.moved)
    }

    pub(crate) fn held(&self) -> Option<&str> {
        match &self.drag.as_ref()?.held {
            Held::Candidate(name) | Held::Loaded(name) => Some(name),
            Held::Conversation => None,
        }
    }

    pub(crate) const fn hovered(&self) -> usize {
        self.index
    }

    pub(crate) fn open(&mut self, now: Instant) {
        *self = Self {
            opened_at: Some(now),
            ..Self::default()
        };
    }

    pub(crate) fn close(&mut self) {
        *self = Self::default();
    }

    pub(crate) const fn is_open(&self) -> bool {
        self.opened_at.is_some()
    }

    pub(crate) fn shown(&self, now: Instant) -> f64 {
        self.opened_at.map_or(0.0, |at| {
            FADE.eased(now.saturating_duration_since(at)).unwrap_or(1.0)
        })
    }

    pub(crate) fn is_moving(&self, now: Instant) -> bool {
        let cooling = |list: &[(String, Instant)]| {
            list.iter()
                .any(|(_, at)| now.saturating_duration_since(*at) < COOLING)
        };
        self.opened_at
            .is_some_and(|at| FADE.lasts(now.saturating_duration_since(at)))
            || cooling(&self.flashes)
            || cooling(&self.starred)
    }

    pub(crate) fn filter(&self) -> &str {
        &self.filter
    }

    pub(crate) const fn scroll(&self) -> usize {
        self.scroll
    }

    pub(crate) const fn index(&self) -> usize {
        self.index
    }

    pub(crate) const fn drag(&self) -> Option<&Drag> {
        self.drag.as_ref()
    }

    pub(crate) fn flash(&mut self, name: &str, now: Instant) {
        warm(&mut self.flashes, name, now);
    }

    pub(crate) fn star(&mut self, name: &str, now: Instant) {
        warm(&mut self.starred, name, now);
    }

    pub(crate) fn flash_of(&self, name: &str, now: Instant) -> f64 {
        heat_of(&self.flashes, name, now)
    }

    pub(crate) fn star_of(&self, name: &str, now: Instant) -> f64 {
        heat_of(&self.starred, name, now)
    }

    pub(crate) fn follow(&mut self, name: &str, board: &Board<'_>) {
        if let Some(index) = board
            .candidates
            .iter()
            .position(|candidate| candidate.entry.name == name)
        {
            self.index = index;
            self.keep_in_sight(board);
        }
    }

    fn keep_in_sight(&mut self, board: &Board<'_>) {
        if self.index < self.scroll {
            self.scroll = self.index;
        }
        let shown = board.rows.len().max(1);
        if self.index >= self.scroll + shown {
            self.scroll = self.index + 1 - shown;
        }
    }
}

fn warm(list: &mut Vec<(String, Instant)>, name: &str, now: Instant) {
    list.retain(|(_, at)| now.saturating_duration_since(*at) < COOLING);
    list.retain(|(warmed, _)| warmed != name);
    list.push((name.to_owned(), now));
}

fn heat_of(list: &[(String, Instant)], name: &str, now: Instant) -> f64 {
    list.iter()
        .find(|(warmed, _)| warmed == name)
        .map_or(0.0, |(_, at)| {
            let progress = now.saturating_duration_since(*at).as_secs_f64() / COOLING.as_secs_f64();
            (1.0 - progress.min(1.0)).powi(3)
        })
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/skills/mod.rs"]
mod tests;
