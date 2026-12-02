mod skills;

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::thread;

use dot_api::{
    Cancellation, CatalogError, CatalogFailure, Cause, Credential, Listing, Skill, SkillCatalog,
};
use dot_process::LoginPath;

use crate::claude_code::error::ClaudeCodeError;
use crate::claude_code::launch::Running;
use crate::claude_code::listen::{Early, Incoming, QUEUED, read_lines};
use crate::claude_code::listing::{Inbox, MOST_KEPT, ask, is_a_plain_name};
use crate::claude_code::project::Trust;
use crate::claude_code::{ClaudeCodeChat, EXIT_GRACE};

use self::skills::skills_of;

const ARGUMENTS: [&str; 6] = [
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
];
const INITIALIZE: (&str, &str) = ("dot-catalog-offered", "initialize");
const SKILLS_MENU: (&str, &str) = ("dot-catalog-skills", "get_skills_dialog");
const PATH_VARIABLE: &str = "PATH";

pub(crate) struct ClaudeCodeCatalog {
    program: Option<PathBuf>,
    project: Option<PathBuf>,
    workspace: Option<PathBuf>,
    home: Option<PathBuf>,
    login_path: LoginPath,
}

struct Questioning<'s, 'r> {
    stdin: &'s mut Option<ChildStdin>,
    early: Early<'r>,
}

impl ClaudeCodeChat {
    pub(crate) fn catalog(&self, project: Option<&Path>) -> ClaudeCodeCatalog {
        ClaudeCodeCatalog {
            program: self.program.clone(),
            project: project.map(Path::to_path_buf),
            workspace: self.workspace.clone(),
            home: self.trust.home(),
            login_path: self.login_path.clone(),
        }
    }

    pub(crate) fn list_skill(&mut self, name: &str, listed: bool) {
        if !listed {
            self.named.skills.remove(name);
            return;
        }
        if is_a_plain_name(name) && self.named.skills.len() < MOST_KEPT {
            self.named.skills.insert(name.to_owned());
        }
    }

    pub(crate) fn listed_skills(&self) -> Vec<String> {
        if self.listings.skills == Listing::Always {
            return Vec::new();
        }
        self.named.skills.iter().cloned().collect()
    }
}

impl SkillCatalog for ClaudeCodeCatalog {
    fn skills(
        &self,
        credential: &Credential,
        cancellation: &Cancellation,
    ) -> Result<Vec<Skill>, CatalogError> {
        if !matches!(credential, Credential::ClaudeCode) {
            return Err(CatalogError::new(CatalogFailure::NotThroughClaudeCode));
        }
        let program = self
            .program
            .as_deref()
            .ok_or_else(|| silent(ClaudeCodeError::Missing))?;
        let folder = self.folder()?;
        let launch = self.command(program, folder);
        let (running, pipes) = Running::start(launch, cancellation).map_err(silent)?;

        let mut stdin = pipes.stdin;
        let (sender, receiver) = mpsc::sync_channel(QUEUED);
        match pipes.stdout {
            Some(stdout) => drop(thread::spawn(move || read_lines(stdout, &sender))),
            None => drop(sender.send(Incoming::Ended(Ok(())))),
        }
        let mut questioning = Questioning {
            stdin: &mut stdin,
            early: Early::new(&receiver),
        };
        let menu = ask(&mut questioning, INITIALIZE, None)
            .and_then(|_| ask(&mut questioning, SKILLS_MENU, None));
        drop(stdin);
        let finished = running.finish(EXIT_GRACE);

        if cancellation.is_cancelled() {
            return Err(CatalogError::new(CatalogFailure::Stopped));
        }
        finished.map_err(silent)?;
        let menu = menu.ok_or_else(|| silent(ClaudeCodeError::Unanswered))?;
        Ok(skills_of(&menu))
    }
}

impl ClaudeCodeCatalog {
    fn folder(&self) -> Result<&Path, CatalogError> {
        if let Some(project) = &self.project {
            return Ok(project);
        }
        let workspace = self
            .workspace
            .as_deref()
            .ok_or_else(|| silent(ClaudeCodeError::NoWorkspace))?;
        fs::create_dir_all(workspace).map_err(silent)?;
        Ok(workspace)
    }

    fn command(&self, program: &Path, folder: &Path) -> Command {
        let mut command = dot_process::command(program);
        command.args(ARGUMENTS);
        let unanswered = Trust::new(self.home.clone());
        if let Some(sources) = unanswered.decided_sources(folder).arguments() {
            command.args(sources);
        }
        if let Some(path) = self.login_path.read() {
            command.env(PATH_VARIABLE, path);
        }
        command
            .current_dir(folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }
}

impl Inbox for Questioning<'_, '_> {
    fn send(&mut self, line: &[u8]) -> io::Result<()> {
        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))?;
        stdin.write_all(line)?;
        stdin.flush()
    }

    fn next_line(&mut self) -> Option<Vec<u8>> {
        self.early.next_line()
    }

    fn aside(&mut self, _before_the_answer: Vec<u8>) {}
}

fn silent(cause: impl Into<Cause>) -> CatalogError {
    CatalogError::caused_by(CatalogFailure::ClaudeCodeSilent, cause)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/catalog/mod.rs"]
mod tests;
