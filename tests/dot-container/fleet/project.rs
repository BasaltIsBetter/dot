use super::*;
use crate::engine::tests::Scratch;

#[test]
fn an_agent_never_sees_a_whole_home_nor_a_whole_disk() {
    let home = Scratch::new("project-home");
    let project = home.path().join("project");
    fs::create_dir(&project).unwrap();

    for wide in [Path::new("/"), home.path(), home.path().parent().unwrap()] {
        let refused = Project::new(wide, Some(home.path()), None);
        assert!(matches!(refused, Err(ProjectError::TooWide(_))), "{wide:?}");
    }
    assert_eq!(
        Project::new(&project, Some(home.path()), None)
            .unwrap()
            .path(),
        project
    );
}

#[test]
fn a_link_to_the_home_is_the_home() {
    let home = Scratch::new("project-link");
    let elsewhere = Scratch::new("project-elsewhere");
    let link = elsewhere.path().join("link");
    std::os::unix::fs::symlink(home.path(), &link).unwrap();

    assert!(matches!(
        Project::new(&link, Some(home.path()), None),
        Err(ProjectError::TooWide(_))
    ));
}

#[test]
fn a_path_never_becomes_an_option_of_a_mount() {
    let scratch = Scratch::new("project-mount");
    for name in ["a,readonly=false", "a:b", "a\"b", "a\nb"] {
        let folder = scratch.path().join(name);
        fs::create_dir(&folder).unwrap();

        let refused = Project::new(&folder, None, None);

        assert!(
            matches!(refused, Err(ProjectError::Unmountable(_))),
            "{name:?}"
        );
    }
}

#[test]
fn a_file_is_no_project() {
    let scratch = Scratch::new("project-file");
    scratch.write("file", "");

    assert!(Project::new(&scratch.path().join("file"), None, None).is_err());
    assert!(Project::new(&scratch.path().join("nowhere"), None, None).is_err());
}

#[test]
fn a_project_that_holds_the_agents_is_refused_even_before_they_exist() {
    let scratch = Scratch::new("project-agents");
    let elsewhere = Scratch::new("project-agents-elsewhere");
    let project = scratch.path().join("config");
    fs::create_dir(&project).unwrap();
    let link = elsewhere.path().join("link");
    std::os::unix::fs::symlink(scratch.path(), &link).unwrap();

    for agents in [
        project.join("dot/agents"),
        project.clone(),
        link.join("config/dot/agents"),
    ] {
        let refused = Project::new(&project, None, Some(&agents));
        assert!(
            matches!(refused, Err(ProjectError::HoldsTheAgents(_))),
            "{agents:?}"
        );
    }
    let beside = scratch.path().join("agents");
    assert!(Project::new(&project, None, Some(&beside)).is_ok());
    assert!(Project::new(&project.join("../config"), None, Some(&beside)).is_ok());
}

#[test]
fn finds_what_decides_what_runs_later_at_the_top_of_the_project() {
    let scratch = Scratch::new("project-protected");
    for folder in [".git", ".claude", "src", ".github", ".husky"] {
        fs::create_dir(scratch.path().join(folder)).unwrap();
    }
    for file in [".envrc", ".gitignore", "Cargo.toml", ".mcp.json"] {
        scratch.write(file, "");
    }
    let project = Project::new(scratch.path(), None, None).unwrap();

    let protected = project.protected().unwrap();

    let names: Vec<_> = protected
        .iter()
        .map(|path| path.strip_prefix(scratch.path()).unwrap())
        .collect();
    assert_eq!(
        names,
        [
            Path::new(".claude"),
            Path::new(".envrc"),
            Path::new(".git"),
            Path::new(".husky"),
            Path::new(".mcp.json")
        ]
    );
}

#[test]
fn a_project_without_any_protects_nothing() {
    let scratch = Scratch::new("project-unprotected");
    scratch.write("main.rs", "");

    let project = Project::new(scratch.path(), None, None).unwrap();

    assert_eq!(project.protected().unwrap(), [] as [PathBuf; 0]);
}

#[test]
fn what_decides_what_runs_later_is_never_a_link() {
    let scratch = Scratch::new("project-protected-link");
    let elsewhere = Scratch::new("project-protected-elsewhere");
    std::os::unix::fs::symlink(elsewhere.path(), scratch.path().join(".cargo")).unwrap();
    let project = Project::new(scratch.path(), None, None).unwrap();

    let refused = project.protected();

    assert!(matches!(refused, Err(ProjectError::ProtectedLink(path)) if path.ends_with(".cargo")));
}
