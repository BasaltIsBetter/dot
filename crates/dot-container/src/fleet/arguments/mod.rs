mod script;

use std::path::PathBuf;

use crate::engine::EngineKind;
use crate::fleet::project::Project;
use crate::spec::{Access, AgentName, AgentSpec, Network};

pub(crate) use self::script::Ending;

pub(crate) const AGENT_LABEL: &str = "dev.dot.agent";
pub(crate) const FOLDER_LABEL: &str = "dev.dot.folder";
pub(crate) const FINGERPRINT_LABEL: &str = "dev.dot.fingerprint";
pub(crate) const CALL_VARIABLE: &str = "DOT_CALL";
const HOME: &str = "/home/agent";
const TEMPORARY: &str = "/tmp";
const CLAUDE: &str = "claude";
const PROCESSES: &str = "/proc";
const SECONDS_BETWEEN_LOOKS: &str = "10";
const LOOKS_BEFORE_SLEEPING: &str = "6";
const KIB: u64 = 1_024;
const SMALLEST_TEMPORARY_KIB: u64 = 1;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Who the container runs as: the user, so that what it writes in the project is theirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Owner {
    pub(crate) user: u32,
    pub(crate) group: u32,
}

/// Where a container works, and for whom.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Site<'a> {
    pub(crate) project: &'a Project,
    /// What of the project stays read-only for an agent that may change it: see
    /// [`Project::protected`].
    pub(crate) protected: &'a [PathBuf],
    pub(crate) kind: EngineKind,
    pub(crate) owner: Owner,
}

pub(crate) fn container_name(name: &AgentName, project: &Project) -> String {
    format!("dot-{name}-{:016x}", hash(project.text().as_bytes()))
}

/// The volume that is the agent's home in one project, for one user: its sign-in, its
/// conversations and its settings are seen from no other project, and by no other user of the
/// same engine.
pub(crate) fn home_volume(name: &AgentName, site: &Site<'_>) -> String {
    let owned = format!("{}\0{}", site.owner.user, site.project.text());
    format!("dot-agent-{name}-{:016x}", hash(owned.as_bytes()))
}

pub(crate) fn create(
    container: &str,
    agent: (&AgentName, &AgentSpec),
    site: &Site<'_>,
) -> Vec<String> {
    let settings = settings(agent, site);
    let fingerprint = fingerprint(&settings);
    let mut arguments = strings(&["create", "--name", container]);
    arguments.extend(strings(&["--label"]));
    arguments.push(format!("{FINGERPRINT_LABEL}={fingerprint}"));
    arguments.extend(settings);
    arguments
}

/// The mark of everything a container was created with: another one means another container.
pub(crate) fn fingerprint_of(agent: (&AgentName, &AgentSpec), site: &Site<'_>) -> String {
    fingerprint(&settings(agent, site))
}

pub(crate) fn call(
    container: &str,
    spec: &AgentSpec,
    project: &Project,
    (mark, goes_on): (&str, bool),
) -> Vec<String> {
    let mut arguments = strings(&["exec", "--interactive"]);
    for variable in &spec.env {
        arguments.extend(strings(&["--env", variable]));
    }
    arguments.extend(strings(&["--env", &format!("{CALL_VARIABLE}={mark}")]));
    arguments.extend(strings(&["--workdir", &workdir(spec, project), container]));
    if spec.command.is_empty() {
        arguments.extend(claude(spec, goes_on));
    } else {
        arguments.extend(spec.command.iter().cloned());
    }
    arguments
}

pub(crate) fn end_call(container: &str, mark: &str, ending: Ending) -> Vec<String> {
    let script = script::end_call();
    strings(&[
        "exec",
        container,
        "sh",
        "-c",
        &script,
        "dot-end-call",
        mark,
        ending.word(),
    ])
}

pub(crate) fn stop(container: &str) -> Vec<String> {
    strings(&["stop", "--time", "2", container])
}

pub(crate) fn sign_in(container: &str) -> Vec<String> {
    strings(&[
        "exec",
        "--interactive",
        "--tty",
        container,
        CLAUDE,
        "auth",
        "login",
    ])
}

/// Nothing of the image can be changed: what an agent keeps lies in its home, what it needs for a
/// while in a `/tmp` of half its memory at most, which ends with the container.
fn settings((name, spec): (&AgentName, &AgentSpec), site: &Site<'_>) -> Vec<String> {
    let folder = site.project.text();
    let mut arguments = strings(&["--init", "--cap-drop", "ALL", "--read-only"]);
    arguments.extend(strings(&["--security-opt", "no-new-privileges"]));
    arguments.extend(strings(&["--memory", &spec.memory]));
    arguments.extend(strings(&["--memory-swap", &spec.memory]));
    arguments.extend(strings(&["--cpus", &spec.cpus.to_string()]));
    arguments.extend(strings(&["--pids-limit", &spec.processes.to_string()]));
    arguments.push("--user".to_owned());
    arguments.push(format!("{}:{}", site.owner.user, site.owner.group));
    if site.kind == EngineKind::Podman {
        arguments.push("--userns=keep-id".to_owned());
    }
    if spec.network == Network::None {
        arguments.extend(strings(&["--network", "none"]));
    }
    for (label, value) in [(AGENT_LABEL, name.as_str()), (FOLDER_LABEL, &folder)] {
        arguments.push("--label".to_owned());
        arguments.push(format!("{label}={value}"));
    }
    arguments.push("--env".to_owned());
    arguments.push(format!("HOME={HOME}"));
    arguments.push("--mount".to_owned());
    arguments.push(format!(
        "type=volume,source={},target={HOME}",
        home_volume(name, site)
    ));
    let temporary = (spec.memory_in_bytes() / 2 / KIB).max(SMALLEST_TEMPORARY_KIB);
    arguments.push("--tmpfs".to_owned());
    arguments.push(format!(
        "{TEMPORARY}:rw,exec,nosuid,nodev,size={temporary}k,mode=1777"
    ));
    match spec.workspace {
        Access::None => {}
        Access::Read => arguments.extend(mount(&folder, ",readonly")),
        Access::Write => {
            arguments.extend(mount(&folder, ""));
            for protected in site.protected {
                arguments.extend(mount(&protected.display().to_string(), ",readonly"));
            }
        }
    }
    arguments.push("--entrypoint".to_owned());
    arguments.push(String::new());
    arguments.push(spec.image.clone());
    arguments.extend(strings(&[
        "sh",
        "-c",
        &script::keeper(),
        "dot-agent-keeper",
        PROCESSES,
        SECONDS_BETWEEN_LOOKS,
        LOOKS_BEFORE_SLEEPING,
    ]));
    arguments
}

fn mount(path: &str, mode: &str) -> [String; 2] {
    [
        "--mount".to_owned(),
        format!("type=bind,source={path},target={path}{mode}"),
    ]
}

/// The project lies at the same path inside as outside: the paths an agent names are the user's,
/// and Claude Code keeps the conversations of two projects apart.
fn workdir(spec: &AgentSpec, project: &Project) -> String {
    match spec.workspace {
        Access::None => HOME.to_owned(),
        Access::Read | Access::Write => project.text(),
    }
}

/// Claude Code asks nobody inside: what it may touch is decided by the container.
fn claude(spec: &AgentSpec, goes_on: bool) -> Vec<String> {
    let mut arguments = strings(&[
        CLAUDE,
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--permission-mode",
        "bypassPermissions",
    ]);
    if let Some(model) = &spec.model {
        arguments.extend(strings(&["--model", model]));
    }
    if !spec.instructions.is_empty() {
        arguments.extend(strings(&["--append-system-prompt", &spec.instructions]));
    }
    if goes_on {
        arguments.push("--continue".to_owned());
    }
    arguments
}

fn fingerprint(settings: &[String]) -> String {
    format!("{:016x}", hash(settings.join("\0").as_bytes()))
}

fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(FNV_OFFSET, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
    })
}

fn strings(arguments: &[&str]) -> Vec<String> {
    arguments
        .iter()
        .map(|&argument| argument.to_owned())
        .collect()
}

#[cfg(test)]
#[path = "../../../../../tests/dot-container/fleet/arguments/mod.rs"]
mod tests;
