use std::time::Instant;

use crate::app::{DesktopApp, Parts};
use crate::keeping::KeptNews;
use crate::sessions::{Making, Wiring};

impl<P: Parts> DesktopApp<'_, P> {
    pub(super) fn start_keeping(&mut self) {
        self.keeping.start(self.sessions.kept_ids());
    }

    pub(super) fn kept_news(&mut self, landed: KeptNews, now: Instant) {
        match landed {
            KeptNews::Restored(restored) => {
                let making = Making {
                    open: &mut self.open,
                    wiring: Wiring {
                        connector: &self.connector,
                        answering: (self.settings.permissions, self.settings.tuning),
                        mailbox: &self.mailbox,
                    },
                };
                self.sessions
                    .restore(restored, making, (now, self.translator));
                self.keeping.restored();
                self.refresh_status();
            }
            KeptNews::Unrestored => {
                tracing::warn!("the sessions kept could not be restored: this launch keeps none");
            }
            KeptNews::Prompts(older) => {
                self.recall.add_older(older);
                self.keeping.loaded();
            }
            KeptNews::Arranged(outcome) => self.keeping.arranged(outcome, now),
            KeptNews::Saved(outcome) => self.keeping.saved(outcome, now),
        }
    }

    pub(super) fn keep_what_changed(&mut self, now: Instant) {
        if !self.keeping.may_write(now) {
            return;
        }
        let same_sessions = self
            .keeping
            .last_arrangement()
            .is_some_and(|last| self.sessions.has_the_sessions_of(last));
        if self.keeping.has_restored() && !same_sessions {
            self.keeping.arrange(self.sessions.arrangement());
        }
        self.keeping
            .keep_prompts(self.recall.prompts(), self.recall.changes());
    }

    pub(super) fn keep_everything(&mut self) {
        self.keeping.write_at_once();
        let arranged = self
            .keeping
            .last_arrangement()
            .is_some_and(|last| self.sessions.is_arranged_as(last));
        if self.keeping.has_restored() && !arranged {
            self.keeping.arrange(self.sessions.arrangement());
        }
        self.keeping
            .keep_prompts(self.recall.prompts(), self.recall.changes());
        self.keeping.finish();
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/app/kept/mod.rs"]
mod tests;
