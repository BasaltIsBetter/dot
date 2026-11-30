use std::path::Path;

use super::*;
use crate::engine::tests::Scratch;

const OWNER: Owner = Owner {
    user: 1000,
    group: 1001,
};

fn name() -> AgentName {
    AgentName::parse("reviewer").unwrap()
}

fn project(scratch: &Scratch) -> Project {
    Project::new(scratch.path(), None, None).unwrap()
}

fn site<'a>(project: &'a Project, protected: &'a [PathBuf]) -> Site<'a> {
    Site {
        project,
        protected,
        kind: EngineKind::Docker,
        owner: OWNER,
    }
}

fn created(spec: &AgentSpec, site: &Site<'_>) -> String {
    create("box", (&name(), spec), site).join(" ")
}

fn writes(protected_in: &Project, names: &[&str]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|name| protected_in.path().join(name))
        .collect()
}

fn mount_of(path: &Path, mode: &str) -> String {
    let path = path.display();
    format!("type=bind,source={path},target={path}{mode}")
}

#[test]
fn a_container_is_locked_down() {
    let scratch = Scratch::new("arguments-locked");
    let project = project(&scratch);
    let created = created(&AgentSpec::default(), &site(&project, &[]));

    for lock in [
        "--cap-drop ALL",
        "--read-only",
        "--security-opt no-new-privileges",
        "--memory 2g",
        "--memory-swap 2g",
        "--cpus 2",
        "--pids-limit 512",
        "--user 1000:1001",
    ] {
        assert!(created.contains(lock), "{lock}: {created}");
    }
    assert!(!created.contains("--privileged"));
    assert!(!created.contains("docker.sock"));
}

#[test]
fn the_project_is_seen_as_much_as_described_at_its_own_path() {
    let scratch = Scratch::new("arguments-mount");
    let project = project(&scratch);
    let with = |workspace| AgentSpec {
        workspace,
        ..AgentSpec::default()
    };
    let site = site(&project, &[]);
    let mount = mount_of(project.path(), "");

    let read = created(&with(Access::Read), &site);
    let write = created(&with(Access::Write), &site);
    let none = created(&with(Access::None), &site);

    assert!(read.contains(&format!("{mount},readonly")));
    assert!(write.contains(&mount) && !write.contains("readonly"));
    assert!(!none.contains("type=bind"));
}

#[test]
fn what_runs_later_on_the_machine_stays_read_only_for_an_agent_that_writes() {
    let scratch = Scratch::new("arguments-protected");
    let project = project(&scratch);
    let protected = writes(&project, &[".claude", ".git"]);
    let site = site(&project, &protected);
    let with = |workspace| AgentSpec {
        workspace,
        ..AgentSpec::default()
    };

    let write = created(&with(Access::Write), &site);
    let read = created(&with(Access::Read), &site);

    for protected in &protected {
        let read_only = mount_of(protected, ",readonly");
        assert!(write.contains(&read_only), "{read_only}: {write}");
        assert!(!read.contains(&read_only));
    }
    assert!(write.contains(&mount_of(project.path(), "")));
}

#[test]
fn what_the_project_protects_is_part_of_the_fingerprint() {
    let scratch = Scratch::new("arguments-protected-fingerprint");
    let project = project(&scratch);
    let protected = writes(&project, &[".git"]);
    let spec = AgentSpec {
        workspace: Access::Write,
        ..AgentSpec::default()
    };

    let bare = fingerprint_of((&name(), &spec), &site(&project, &[]));
    let guarded = fingerprint_of((&name(), &spec), &site(&project, &protected));

    assert_ne!(bare, guarded);
}

#[test]
fn an_agent_without_network_has_none() {
    let scratch = Scratch::new("arguments-network");
    let project = project(&scratch);
    let spec = AgentSpec {
        network: Network::None,
        ..AgentSpec::default()
    };

    assert!(created(&spec, &site(&project, &[])).contains("--network none"));
}

#[test]
fn podman_keeps_the_identity_of_the_user() {
    let scratch = Scratch::new("arguments-podman");
    let project = project(&scratch);
    let spec = AgentSpec::default();
    let podman = Site {
        kind: EngineKind::Podman,
        ..site(&project, &[])
    };

    assert!(created(&spec, &podman).contains("--userns=keep-id"));
    assert!(!created(&spec, &site(&project, &[])).contains("--userns"));
}

#[test]
fn another_description_makes_another_fingerprint() {
    let scratch = Scratch::new("arguments-fingerprint");
    let project = project(&scratch);
    let site = site(&project, &[]);
    let spec = AgentSpec::default();
    let wider = AgentSpec {
        workspace: Access::Write,
        ..AgentSpec::default()
    };
    let fingerprint = |spec| fingerprint_of((&name(), spec), &site);

    assert_eq!(fingerprint(&spec), fingerprint(&spec));
    assert_ne!(fingerprint(&spec), fingerprint(&wider));
    assert!(created(&spec, &site).contains(&fingerprint(&spec)));
}

#[test]
fn each_project_has_a_container_of_its_own() {
    let one = Scratch::new("arguments-one");
    let other = Scratch::new("arguments-other");

    assert_ne!(
        container_name(&name(), &project(&one)),
        container_name(&name(), &project(&other))
    );
}

#[test]
fn each_project_and_each_user_has_a_home_of_its_own() {
    let one = Scratch::new("arguments-home-one");
    let other = Scratch::new("arguments-home-other");
    let (one, other) = (project(&one), project(&other));
    let someone_else = Site {
        owner: Owner {
            user: 1002,
            ..OWNER
        },
        ..site(&one, &[])
    };
    let home = home_volume(&name(), &site(&one, &[]));

    assert_eq!(home, home_volume(&name(), &site(&one, &[])));
    assert_ne!(home, home_volume(&name(), &site(&other, &[])));
    assert_ne!(home, home_volume(&name(), &someone_else));
    assert!(home.starts_with("dot-agent-reviewer-"));
    let created = created(&AgentSpec::default(), &site(&one, &[]));
    assert!(created.contains(&format!("type=volume,source={home},target=/home/agent")));
}

#[test]
fn what_an_agent_writes_for_a_while_takes_half_its_memory_at_most() {
    let scratch = Scratch::new("arguments-temporary");
    let project = project(&scratch);
    let with = |memory: &str| AgentSpec {
        memory: memory.to_owned(),
        ..AgentSpec::default()
    };
    let temporary = |memory| {
        let created = created(&with(memory), &site(&project, &[]));
        let size = created.split_once(",size=").unwrap().1;
        size.split_once(',').unwrap().0.to_owned()
    };

    assert_eq!(temporary("2g"), "1048576k");
    assert_eq!(temporary("512m"), "262144k");
    assert_eq!(temporary("8192k"), "4096k");
    assert_eq!(temporary("1b"), "1k");
    assert!(created(&with("2g"), &site(&project, &[])).contains("--tmpfs /tmp:rw,exec,"));
}

#[test]
fn the_container_lives_while_someone_works_in_it_and_no_longer() {
    let scratch = Scratch::new("arguments-keeper");
    let project = project(&scratch);

    let created = create(
        "box",
        (&name(), &AgentSpec::default()),
        &site(&project, &[]),
    );

    let keeper = created
        .iter()
        .position(|argument| *argument == script::keeper())
        .unwrap();
    assert_eq!(created[keeper - 2..keeper], ["sh", "-c"]);
    assert_eq!(
        created[keeper + 1..],
        ["dot-agent-keeper", "/proc", "10", "6"]
    );
    assert!(!created.join(" ").contains("infinity"));
}

#[test]
fn a_hash_never_changes_from_one_version_to_the_next() {
    assert_eq!(hash(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(hash(b"a"), 0xaf63_dc4c_8601_ec8c);
}

#[test]
fn claude_code_answers_unless_the_agent_has_a_program() {
    let scratch = Scratch::new("arguments-call");
    let project = project(&scratch);
    let claude = AgentSpec {
        model: Some("haiku".to_owned()),
        instructions: "Review.".to_owned(),
        env: vec!["TOKEN".to_owned()],
        ..AgentSpec::default()
    };
    let program = AgentSpec {
        command: vec!["wc".to_owned(), "-w".to_owned()],
        ..AgentSpec::default()
    };

    let asked = call("box", &claude, &project, ("m4rk", true)).join(" ");
    let ran = call("box", &program, &project, ("m4rk", true)).join(" ");

    assert!(asked.starts_with("exec --interactive --env TOKEN --env DOT_CALL=m4rk --workdir "));
    assert!(asked.contains("box claude -p --output-format stream-json"));
    assert!(asked.ends_with("--model haiku --append-system-prompt Review. --continue"));
    assert!(ran.ends_with("box wc -w"));
}

#[test]
fn an_agent_works_in_the_project_unless_it_does_not_see_it() {
    let scratch = Scratch::new("arguments-workdir");
    let project = project(&scratch);
    let asked = |workspace| {
        let spec = AgentSpec {
            workspace,
            ..AgentSpec::default()
        };
        call("box", &spec, &project, ("m4rk", false))
    };
    let workdir = |workspace| {
        let asked = asked(workspace);
        let at = asked
            .iter()
            .position(|argument| argument == "--workdir")
            .unwrap();
        asked[at + 1].clone()
    };

    assert_eq!(workdir(Access::Read), project.text());
    assert_eq!(workdir(Access::Write), project.text());
    assert_eq!(workdir(Access::None), "/home/agent");
    assert!(!asked(Access::Read).contains(&"--continue".to_owned()));
}

#[test]
fn signs_in_through_claude_code_in_the_terminal() {
    assert_eq!(
        sign_in("box"),
        [
            "exec",
            "--interactive",
            "--tty",
            "box",
            "claude",
            "auth",
            "login"
        ]
    );
}

#[test]
fn ending_a_call_says_how_it_ended() {
    let finished = end_call("box", "m4rk", Ending::Finished);
    let abandoned = end_call("box", "m4rk", Ending::Abandoned);

    assert_eq!(finished[..3], ["exec", "box", "sh"]);
    assert_eq!(finished[5..], ["dot-end-call", "m4rk", "finished"]);
    assert_eq!(abandoned[5..], ["dot-end-call", "m4rk", "abandoned"]);
}

fn marked(mark: &str) -> std::process::Child {
    dot_process::command("sleep")
        .arg("30")
        .env(CALL_VARIABLE, mark)
        .spawn()
        .unwrap()
}

fn run_inside(arguments: &[String]) -> std::process::ExitStatus {
    dot_process::command(&arguments[2])
        .args(&arguments[3..])
        .status()
        .unwrap()
}

#[test]
fn ends_every_process_of_a_call_and_no_other() {
    if !cfg!(target_os = "linux") {
        return;
    }
    let mut first = marked("m4rk");
    let mut second = marked("m4rk");
    let mut other = marked("m4rk2");

    let status = run_inside(&end_call("box", "m4rk", Ending::Finished));

    assert!(status.success());
    assert!(!first.wait().unwrap().success());
    assert!(!second.wait().unwrap().success());
    assert!(other.try_wait().unwrap().is_none());
    dot_process::stop(&mut other).unwrap();
}

#[test]
fn an_abandoned_call_whose_first_process_is_gone_stops_the_whole_container() {
    let mut left = marked("m4rk3");

    let status = run_inside(&end_call("box", "m4rk3", Ending::Abandoned));

    assert_eq!(status.code(), Some(3));
    assert!(left.try_wait().unwrap().is_none());
    dot_process::stop(&mut left).unwrap();
}
