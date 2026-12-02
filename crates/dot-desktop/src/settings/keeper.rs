use std::sync::{Arc, Mutex, PoisonError};

use dot_api::{Preferences, PreferencesError, Settings};

use crate::worker::{Mailbox, Workers};

const KEEPER_FELL: &str = "the settings writer stopped";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SettingsNews {
    Saved,
    Unsaved(PreferencesError),
}

pub(crate) struct Keeper<F, M> {
    preferences: Arc<F>,
    defaults: Settings,
    workers: Workers<M>,
    written: Arc<Mutex<u64>>,
    latest: u64,
    trusted_written: Arc<Mutex<u64>>,
    latest_trusted: u64,
    favorites_written: Arc<Mutex<u64>>,
    latest_favorites: u64,
}

impl<F: Preferences + 'static, M: Mailbox<SettingsNews>> Keeper<F, M> {
    pub(crate) fn new(preferences: F, defaults: Settings, mailbox: M) -> Self {
        Self {
            preferences: Arc::new(preferences),
            defaults,
            workers: Workers::new(mailbox),
            written: Arc::default(),
            latest: 0,
            trusted_written: Arc::default(),
            latest_trusted: 0,
            favorites_written: Arc::default(),
            latest_favorites: 0,
        }
    }

    pub(crate) const fn defaults(&self) -> &Settings {
        &self.defaults
    }

    pub(crate) fn keep(&mut self, settings: Settings) {
        self.latest += 1;
        let generation = self.latest;
        let preferences = Arc::clone(&self.preferences);
        let written = Arc::clone(&self.written);
        let defaults = self.defaults;
        self.workers.spawn(
            move |_| {
                saved_unless_outdated(&written, generation, || {
                    preferences.save(&settings, &defaults)
                })
            },
            || Some(fell()),
        );
    }

    pub(crate) fn keep_trusted(&mut self, folders: Vec<String>) {
        self.latest_trusted += 1;
        let generation = self.latest_trusted;
        let preferences = Arc::clone(&self.preferences);
        let written = Arc::clone(&self.trusted_written);
        self.workers.spawn(
            move |_| {
                saved_unless_outdated(&written, generation, || {
                    preferences.keep_trusted_projects(&folders)
                })
            },
            || Some(fell()),
        );
    }

    pub(crate) fn keep_favorites(&mut self, names: Vec<String>) {
        self.latest_favorites += 1;
        let generation = self.latest_favorites;
        let preferences = Arc::clone(&self.preferences);
        let written = Arc::clone(&self.favorites_written);
        self.workers.spawn(
            move |_| {
                saved_unless_outdated(&written, generation, || {
                    preferences.keep_favorite_skills(&names)
                })
            },
            || Some(fell()),
        );
    }

    pub(crate) fn stop(&mut self) {
        self.workers.stop_all();
    }
}

fn saved_unless_outdated(
    written: &Mutex<u64>,
    generation: u64,
    save: impl FnOnce() -> Result<(), PreferencesError>,
) -> SettingsNews {
    let mut last = written.lock().unwrap_or_else(PoisonError::into_inner);
    if *last > generation {
        return SettingsNews::Saved;
    }
    *last = generation;
    match save() {
        Ok(()) => SettingsNews::Saved,
        Err(error) => {
            tracing::warn!(%error, "the settings were not saved");
            SettingsNews::Unsaved(error)
        }
    }
}

fn fell() -> SettingsNews {
    SettingsNews::Unsaved(PreferencesError(KEEPER_FELL.to_owned()))
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/settings/keeper.rs"]
mod tests;
