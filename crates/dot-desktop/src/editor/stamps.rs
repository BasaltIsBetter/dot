use std::sync::{Mutex, MutexGuard, PoisonError};

use dot_api::Stamp;

#[derive(Default)]
pub(crate) struct Stamps(Mutex<Vec<(String, Stamp)>>);

impl Stamps {
    pub(crate) fn of(&self, path: &str) -> Option<Stamp> {
        self.known()
            .iter()
            .find(|(known, _)| known == path)
            .map(|(_, stamp)| *stamp)
    }

    pub(crate) fn keep(&self, path: &str, stamp: Stamp) {
        let mut known = self.known();
        match known.iter_mut().find(|(kept, _)| kept == path) {
            Some((_, kept)) => *kept = stamp,
            None => known.push((path.to_owned(), stamp)),
        }
    }

    pub(crate) fn forget(&self, path: &str) {
        self.known().retain(|(known, _)| known != path);
    }

    fn known(&self) -> MutexGuard<'_, Vec<(String, Stamp)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/editor/stamps.rs"]
mod tests;
