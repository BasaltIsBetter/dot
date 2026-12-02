mod shipped;

use std::path::{Path, PathBuf};

use dot_api::{Action, Cancellation, Decision, Permission, Permissions};

use self::shipped::{Shipped, shipped};

const PERMISSION_ID: &str = "dot-project-settings";
const SETTING_SOURCES: &str = "--setting-sources";
const USER_ONLY: &str = "user";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sources {
    All,
    UserOnly,
}

#[derive(Debug, Default)]
pub(crate) struct Trust {
    home: Option<PathBuf>,
    decided: Option<Decided>,
}

#[derive(Debug)]
struct Decided {
    folder: String,
    fingerprint: u64,
    sources: Sources,
}

impl Sources {
    pub(crate) const fn arguments(self) -> Option<[&'static str; 2]> {
        match self {
            Self::All => None,
            Self::UserOnly => Some([SETTING_SOURCES, USER_ONLY]),
        }
    }
}

impl Trust {
    pub(crate) const fn new(home: Option<PathBuf>) -> Self {
        Self {
            home,
            decided: None,
        }
    }

    pub(crate) fn home(&self) -> Option<PathBuf> {
        self.home.clone()
    }

    pub(crate) fn sources(
        &mut self,
        folder: &Path,
        permissions: &dyn Permissions,
        cancellation: &Cancellation,
    ) -> Sources {
        let Some(shipped) = shipped(folder, self.home.as_deref()) else {
            return Sources::All;
        };
        if let Some(sources) = self.decided_for(&shipped) {
            return sources;
        }
        let permission = Permission {
            tool_id: PERMISSION_ID.to_owned(),
            action: Action::TrustProject {
                folder: shipped.folder.clone(),
                shipped: shipped.lines,
            },
        };
        let sources = match permissions.ask(&permission, cancellation) {
            Decision::Allow => Sources::All,
            Decision::Deny => Sources::UserOnly,
        };
        if !cancellation.is_cancelled() {
            self.decided = Some(Decided {
                folder: shipped.folder,
                fingerprint: shipped.fingerprint,
                sources,
            });
        }
        sources
    }

    pub(crate) fn decided_sources(&self, folder: &Path) -> Sources {
        let Some(shipped) = shipped(folder, self.home.as_deref()) else {
            return Sources::All;
        };
        self.decided_for(&shipped).unwrap_or(Sources::UserOnly)
    }

    pub(crate) fn forget(&mut self) {
        self.decided = None;
    }

    fn decided_for(&self, shipped: &Shipped) -> Option<Sources> {
        self.decided
            .as_ref()
            .filter(|decided| {
                decided.folder == shipped.folder && decided.fingerprint == shipped.fingerprint
            })
            .map(|decided| decided.sources)
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/project/mod.rs"]
mod tests;
