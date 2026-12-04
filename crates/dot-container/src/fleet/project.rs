use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const UNSAFE_IN_A_MOUNT: [char; 3] = [',', '"', ':'];

/// The folder an agent works in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project(PathBuf);

/// Why a folder cannot be handed to an agent.
#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    /// It cannot be found, or read.
    #[error("{}", .0.display())]
    Missing(PathBuf, #[source] io::Error),
    /// It holds far more than a project: an agent must not see the user's whole home or disk.
    #[error("{} is no project: an agent would see far too much", .0.display())]
    TooWide(PathBuf),
    /// It holds the folder where the agents are described: an agent there could rewrite what
    /// the agents may do.
    #[error("{} holds the descriptions of the agents: an agent there could rewrite them", .0.display())]
    HoldsTheAgents(PathBuf),
    /// Its path cannot be written in a mount.
    #[error("the path {} cannot be mounted in a container", .0.display())]
    Unmountable(PathBuf),
    /// What decides what runs later in it is a link: an agent that may change the project could
    /// change where it leads.
    #[error("{} is a link: an agent that may change the project could change where it leads", .0.display())]
    ProtectedLink(PathBuf),
}

impl Project {
    /// Takes `folder` as a project, links followed, for a user whose home is `home` and whose
    /// agents are described in `agents`.
    ///
    /// # Errors
    ///
    /// Returns an error if `folder` is not a folder, if it is the root of the disk, the user's
    /// home or a folder around it, if it holds `agents`, or if its path cannot be written in a
    /// mount.
    pub fn new(
        folder: &Path,
        home: Option<&Path>,
        agents: Option<&Path>,
    ) -> Result<Self, ProjectError> {
        let missing = |error| ProjectError::Missing(folder.to_owned(), error);
        let resolved = fs::canonicalize(folder).map_err(missing)?;
        if !resolved.is_dir() {
            return Err(missing(io::ErrorKind::NotADirectory.into()));
        }
        let home = home.and_then(|home| fs::canonicalize(home).ok());
        let holds_the_home = home.is_some_and(|home| home.starts_with(&resolved));
        if resolved.parent().is_none() || holds_the_home {
            return Err(ProjectError::TooWide(resolved));
        }
        if agents.is_some_and(|agents| as_it_will_be(agents).starts_with(&resolved)) {
            return Err(ProjectError::HoldsTheAgents(resolved));
        }
        if !mountable(&resolved) {
            return Err(ProjectError::Unmountable(resolved));
        }
        Ok(Self(resolved))
    }

    /// The path of the folder.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// What, at the top of the project, decides what runs later on this machine, as Dot protects
    /// it ([`dot_api::is_protected`]: `.git`, `.claude`, `.envrc`, `.mcp.json`…): an agent that
    /// may change the project sees these read-only. What is missing is not created: an agent can
    /// still create it, as it can change them deeper in the project.
    ///
    /// # Errors
    ///
    /// Returns an error if the folder cannot be read, or if one of them is a link or cannot be
    /// mounted.
    pub(crate) fn protected(&self) -> Result<Vec<PathBuf>, ProjectError> {
        let unreadable = |error| ProjectError::Missing(self.0.clone(), error);
        let mut protected = Vec::new();
        for entry in fs::read_dir(&self.0).map_err(unreadable)? {
            let entry = entry.map_err(unreadable)?;
            if !dot_api::is_protected(&entry.file_name().to_string_lossy()) {
                continue;
            }
            let path = entry.path();
            if entry.file_type().map_err(unreadable)?.is_symlink() {
                return Err(ProjectError::ProtectedLink(path));
            }
            if !mountable(&path) {
                return Err(ProjectError::Unmountable(path));
            }
            protected.push(path);
        }
        protected.sort();
        Ok(protected)
    }

    pub(crate) fn text(&self) -> String {
        self.0.display().to_string()
    }
}

fn mountable(path: &Path) -> bool {
    path.to_str().is_some_and(|path| {
        !path.contains(UNSAFE_IN_A_MOUNT) && !path.chars().any(char::is_control)
    })
}

/// Where `path` lies once its links are followed, even when its last folders do not exist yet.
fn as_it_will_be(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
    let mut missing = Vec::new();
    let mut existing = absolute.as_path();
    loop {
        if let Ok(found) = fs::canonicalize(existing) {
            return missing
                .into_iter()
                .rev()
                .fold(found, |path, name| path.join(name));
        }
        match (existing.parent(), existing.file_name()) {
            (Some(parent), Some(name)) => {
                missing.push(name);
                existing = parent;
            }
            _ => return absolute,
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-container/fleet/project.rs"]
mod tests;
