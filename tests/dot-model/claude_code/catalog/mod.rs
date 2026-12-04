use std::sync::Arc;
use std::time::{Duration, Instant};

use dot_api::{AccessToken, ApiKey, Effort, Model};

use super::*;
use crate::claude_code::tests::FakeClaude;

const OFFERED: &str = r#"{"type":"control_response","response":{"subtype":"success","request_id":"dot-catalog-offered","response":{"commands":[]}}}"#;
const MENU: &str = r#"{"type":"control_response","response":{"subtype":"success","request_id":"dot-catalog-skills","response":{"skills":[{"name":"rust-router","description":"Routes.","tokens":321,"state":"on"},{"name":"figma:figma-use","tokens":200,"state":"on","locked_by":"plugin"}]}}}"#;
const REFUSED: &str = r#"{"type":"control_response","response":{"subtype":"error","request_id":"dot-catalog-offered","error":"unknown"}}"#;
const LONGEST_WAIT: Duration = Duration::from_secs(10);

fn answering(name: &str) -> FakeClaude {
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > arguments.txt\npwd > folder.txt\nIFS= read -r first\nprintf '%s\\n' \"$first\" > first.txt\nprintf '%s\\n' '{OFFERED}'\nIFS= read -r second\nprintf '%s\\n' \"$second\" > second.txt\nprintf '%s\\n' '{MENU}'\ncat > /dev/null\n"
    );
    FakeClaude::running(name, &script)
}

fn catalog_of(claude: &FakeClaude, project: Option<&Path>) -> ClaudeCodeCatalog {
    claude.chat().catalog(project)
}

#[test]
fn asks_claude_code_which_skills_it_has_and_keeps_those_dot_may_list() {
    let claude = answering("catalog-answers");

    let skills = catalog_of(&claude, None)
        .skills(&Credential::ClaudeCode, &Cancellation::new())
        .unwrap();

    assert_eq!(
        skills,
        [Skill {
            name: "rust-router".to_owned(),
            description: "Routes.".to_owned(),
            tokens: 321,
        }]
    );
    assert!(
        claude
            .read("first.txt")
            .contains(r#""subtype":"initialize""#)
    );
    assert!(
        claude
            .read("second.txt")
            .contains(r#""subtype":"get_skills_dialog""#)
    );
}

#[test]
fn starts_claude_code_bare_without_reaching_for_a_model() {
    let claude = answering("catalog-arguments");

    catalog_of(&claude, None)
        .skills(&Credential::ClaudeCode, &Cancellation::new())
        .unwrap();

    let arguments: Vec<String> = claude
        .read("arguments.txt")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(arguments, ARGUMENTS);
}

#[test]
fn runs_in_the_project_and_else_in_dot_s_empty_scratch_folder() {
    let claude = answering("catalog-folder");
    let project = claude.workspace().join("project");
    fs::create_dir_all(&project).unwrap();

    catalog_of(&claude, Some(&project))
        .skills(&Credential::ClaudeCode, &Cancellation::new())
        .unwrap();
    catalog_of(&claude, None)
        .skills(&Credential::ClaudeCode, &Cancellation::new())
        .unwrap();

    let in_project = fs::read_to_string(project.join("folder.txt")).unwrap();
    assert_eq!(
        Path::new(in_project.trim()).canonicalize().unwrap(),
        project.canonicalize().unwrap()
    );
    let in_workspace = claude.read("folder.txt");
    assert_eq!(
        Path::new(in_workspace.trim()).canonicalize().unwrap(),
        claude.works_in().canonicalize().unwrap()
    );
}

#[test]
fn only_claude_code_has_skills() {
    let claude = answering("catalog-api");
    let catalog = catalog_of(&claude, None);
    let key = ApiKey::parse("sk-ant-api03-0123456789abcdef").unwrap();
    let token = AccessToken::parse("sk-ant-oat01-Abc_def-0123456789").unwrap();

    for credential in [Credential::ApiKey(key), Credential::AccessToken(token)] {
        let refused = catalog
            .skills(&credential, &Cancellation::new())
            .unwrap_err();

        assert_eq!(refused.failure(), CatalogFailure::NotThroughClaudeCode);
    }
    assert!(!claude.works_in().join("arguments.txt").exists());
}

#[test]
fn says_claude_code_is_silent_when_it_is_missing() {
    let chat = ClaudeCodeChat::new(Model::OPUS_5_5, Effort::High, None, None, None);

    let refused = chat
        .catalog(None)
        .skills(&Credential::ClaudeCode, &Cancellation::new())
        .unwrap_err();

    assert_eq!(refused.failure(), CatalogFailure::ClaudeCodeSilent);
    assert!(refused.to_string().contains("skills-claude-code-silent"));
}

#[test]
fn says_claude_code_is_silent_when_it_refuses_or_ends_at_once() {
    let refusing =
        format!("#!/bin/sh\nIFS= read -r first\nprintf '%s\\n' '{REFUSED}'\ncat > /dev/null\n");
    for (name, script) in [
        ("catalog-refuses", refusing.as_str()),
        ("catalog-ends", "#!/bin/sh\nexit 0\n"),
    ] {
        let claude = FakeClaude::running(name, script);
        let started = Instant::now();

        let refused = catalog_of(&claude, None)
            .skills(&Credential::ClaudeCode, &Cancellation::new())
            .unwrap_err();

        assert_eq!(
            refused.failure(),
            CatalogFailure::ClaudeCodeSilent,
            "{name}"
        );
        assert!(started.elapsed() < LONGEST_WAIT, "{name}");
    }
}

#[test]
fn stops_claude_code_when_cancelled() {
    let claude = FakeClaude::running("catalog-cancelled", "#!/bin/sh\nsleep 30\n");
    let catalog = Arc::new(catalog_of(&claude, None));
    let cancellation = Cancellation::new();
    let started = Instant::now();

    let asking = {
        let catalog = Arc::clone(&catalog);
        let cancellation = cancellation.clone();
        thread::spawn(move || catalog.skills(&Credential::ClaudeCode, &cancellation))
    };
    thread::sleep(Duration::from_millis(100));
    cancellation.cancel();
    let refused = asking.join().unwrap().unwrap_err();

    assert_eq!(refused.failure(), CatalogFailure::Stopped);
    assert!(started.elapsed() < LONGEST_WAIT);
}
