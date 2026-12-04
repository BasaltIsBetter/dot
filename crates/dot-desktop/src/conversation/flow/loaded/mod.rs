mod draw;

use std::time::Instant;

use dot_api::ToolEnd;
use dot_transcript::heat_after;

use crate::conversation::flow::Conversation;

use self::draw::COOLING;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Shown {
    name: String,
    in_context: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Launch {
    name: String,
    landed: Option<Instant>,
}

#[derive(Debug, Default)]
pub(crate) struct LoadedSkills {
    shown: Vec<Shown>,
    asked: Vec<String>,
    loading: Vec<(String, String)>,
    launches: Vec<Launch>,
    last_landed: Option<Instant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spot {
    Waiting { place: usize, of: usize },
    Pinned { place: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Glow {
    Rest,
    Live,
    Landed(Instant),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pin<'a> {
    pub(crate) name: &'a str,
    pub(crate) spot: Spot,
    pub(crate) glow: Glow,
}

impl LoadedSkills {
    pub(crate) fn see(&mut self, loaded: &[String], in_context: impl Fn(&str) -> bool) {
        let unchanged =
            self.shown.len() == loaded.len()
                && self.shown.iter().zip(loaded).all(|(shown, name)| {
                    shown.name == *name && shown.in_context == in_context(name)
                });
        if unchanged {
            return;
        }
        self.shown = loaded
            .iter()
            .map(|name| Shown {
                name: name.clone(),
                in_context: in_context(name),
            })
            .collect();
    }

    pub(crate) fn ask(&mut self) {
        self.asked = self
            .shown
            .iter()
            .filter(|shown| !shown.in_context)
            .map(|shown| shown.name.clone())
            .collect();
    }

    pub(crate) fn start(&mut self, id: &str, name: &str) {
        self.loading.push((id.to_owned(), name.to_owned()));
    }

    pub(crate) fn end(&mut self, id: &str, end: ToolEnd) {
        let Some(at) = self.loading.iter().position(|(started, _)| started == id) else {
            return;
        };
        let (_, name) = self.loading.remove(at);
        if matches!(end, ToolEnd::Done(_)) {
            self.launches.push(Launch { name, landed: None });
        }
    }

    pub(crate) fn land(&mut self, now: Instant) {
        for launch in self.launches.iter_mut().rev() {
            if launch.landed.is_some() {
                break;
            }
            launch.landed = Some(now);
            self.last_landed = Some(now);
        }
        self.loading.clear();
        self.asked.clear();
    }

    pub(crate) fn is_cooling(&self, now: Instant) -> bool {
        self.last_landed
            .is_some_and(|landed| heat_after(now.saturating_duration_since(landed), COOLING) > 0)
    }

    pub(crate) fn pins(&self, live: bool) -> Vec<Pin<'_>> {
        let waiting = self.shown.iter().filter(|shown| !shown.in_context).count();
        let mut place = 0;
        let mut pinned = 0;
        let mut pins = Vec::with_capacity(self.shown.len());
        for shown in &self.shown {
            let name = shown.name.as_str();
            if !shown.in_context {
                let asked = live && self.asked.iter().any(|asked| asked == name);
                pins.push(Pin {
                    name,
                    spot: Spot::Waiting { place, of: waiting },
                    glow: if asked { Glow::Live } else { Glow::Rest },
                });
                place += 1;
                continue;
            }
            pins.push(Pin {
                name,
                spot: Spot::Pinned { place: pinned },
                glow: self.landed(name).map_or(Glow::Rest, Glow::Landed),
            });
            pinned += 1;
        }
        pins
    }

    fn landed(&self, name: &str) -> Option<Instant> {
        self.launches
            .iter()
            .rev()
            .filter(|launch| launch.name == name)
            .find_map(|launch| launch.landed)
    }
}

impl Conversation {
    pub(crate) fn see_loaded(&mut self, loaded: &[String], in_context: impl Fn(&str) -> bool) {
        self.loaded.see(loaded, in_context);
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/loaded/mod.rs"]
mod tests;
