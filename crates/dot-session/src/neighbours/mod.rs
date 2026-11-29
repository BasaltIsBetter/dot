mod briefing;
mod mailbox;
mod registry;
mod traces;

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use dot_api::{Briefing, Clash, Neighbours, SendError, Sent};

use self::registry::Registry;

const BLANK: char = ' ';

/// The sessions of one window as they meet each other: who changed which file, what each one
/// works on, and the messages they leave each other.
///
/// The binary creates one per window and has every session [`join`](Neighbourhood::join) it.
/// Everything stays in memory, and nothing is kept once Dot quits. At most 4,096 files are
/// followed, the least recently touched forgotten first; a session keeps 20 messages waiting at
/// most, the oldest dropped first.
///
/// # Examples
///
/// ```
/// use std::path::Path;
/// use std::time::Instant;
///
/// use dot_api::Neighbours;
/// use dot_session::Neighbourhood;
///
/// let window = Neighbourhood::new();
/// let (first, second) = (window.join(), window.join());
/// first.shown_as("Dot");
/// second.shown_as("Session 2");
/// let file = Path::new("/projects/dot/src/main.rs");
/// let now = Instant::now();
///
/// second.read(file, now);
/// first.wrote(file, now);
///
/// assert_eq!(second.clash(file, now).and_then(|clash| clash.by).as_deref(), Some("Dot"));
/// assert!(first.clash(file, now).is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct Neighbourhood {
    registry: Arc<Mutex<Registry>>,
}

/// One session's place in a [`Neighbourhood`]: its [`Neighbours`].
///
/// Clones share the place; the session leaves the neighbourhood once the last clone is dropped.
/// The files it changed stay known, under the name it had, so that no session overwrites them
/// unknowingly.
#[derive(Clone, Debug)]
pub struct Neighbour {
    place: Arc<Place>,
}

#[derive(Debug)]
struct Place {
    registry: Arc<Mutex<Registry>>,
    id: u64,
}

impl Neighbourhood {
    /// Creates the neighbourhood of a window, empty.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a session to the neighbourhood and returns its place, without a name yet.
    #[must_use]
    pub fn join(&self) -> Neighbour {
        let id = lock(&self.registry).join();
        Neighbour {
            place: Arc::new(Place {
                registry: Arc::clone(&self.registry),
                id,
            }),
        }
    }
}

impl Neighbour {
    /// Takes `name` as the name the window shows for this session: the other sessions' Claude
    /// write to it and read about it under this name. Nothing changes when it is the same.
    pub fn shown_as(&self, name: &str) {
        self.place.with(|registry, id| registry.name(id, name));
    }
}

impl Neighbours for Neighbour {
    fn read(&self, file: &Path, _now: Instant) {
        self.place.with(|registry, id| registry.read(id, file));
    }

    fn wrote(&self, file: &Path, now: Instant) {
        self.place
            .with(|registry, id| registry.wrote(id, file, now));
    }

    fn clash(&self, file: &Path, now: Instant) -> Option<Clash> {
        self.place
            .with(|registry, id| registry.clash(id, file, now))
    }

    fn begin(&self, folder: Option<&Path>, prompt: &str, now: Instant) -> Option<Briefing> {
        self.place
            .with(|registry, id| registry.begin(id, (folder, prompt), now))
    }

    fn end(&self, now: Instant) {
        self.place.with(|registry, id| registry.end(id, now));
    }

    fn reset(&self) {
        self.place.with(Registry::reset);
    }

    fn send(&self, to: &str, text: &str) -> Result<Sent, SendError> {
        self.place.with(|registry, id| registry.send(id, to, text))
    }
}

impl Place {
    fn with<R>(&self, act: impl FnOnce(&mut Registry, u64) -> R) -> R {
        act(&mut lock(&self.registry), self.id)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        lock(&self.registry).leave(self.id);
    }
}

fn lock(registry: &Mutex<Registry>) -> MutexGuard<'_, Registry> {
    registry.lock().unwrap_or_else(PoisonError::into_inner)
}

fn blanked(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_control() {
                BLANK
            } else {
                character
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/neighbours/mod.rs"]
mod tests;
