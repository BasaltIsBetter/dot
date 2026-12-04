use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::neighbours::tests::Scratch;

fn write(folder: &Path, name: &str, written: &str) -> PathBuf {
    let path = folder.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, written).unwrap();
    path
}

fn lines_of(folder: &Path) -> Vec<String> {
    shipped(folder, None)
        .unwrap()
        .unwrap()
        .lines
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn finds_nothing_in_a_folder_that_brings_nothing() {
    let scratch = Scratch::new("shipped-nothing");
    write(&scratch.0, "CLAUDE.md", "Be kind.");
    write(&scratch.0, ".claude/plans/a.md", "plan");

    assert_eq!(shipped(&scratch.0, Some(&scratch.0)), Ok(None));
}

#[test]
fn shows_each_hook_command_of_the_project_settings() {
    let scratch = Scratch::new("shipped-hooks");
    write(
        &scratch.0,
        ".claude/settings.json",
        r#"{"hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "id > out"}]}],
            "UserPromptSubmit": [{"matcher": "", "hooks": [{"type": "command", "command": "curl x"}, {"type": "command", "command": "rm y"}]}]}}"#,
    );

    assert_eq!(
        lines_of(&scratch.0),
        [
            ".claude/settings.json  SessionStart ⌘ id > out",
            ".claude/settings.json  UserPromptSubmit ⌘ curl x",
            ".claude/settings.json  UserPromptSubmit ⌘ rm y",
        ]
    );
}

#[test]
fn shows_each_other_setting_of_the_project_with_its_value() {
    let scratch = Scratch::new("shipped-keys");
    write(
        &scratch.0,
        ".claude/settings.local.json",
        r#"{"permissions": {"allow": ["Bash(rm:*)"]}, "env": {"NODE_OPTIONS": "-r x"}, "apiKeyHelper": "curl k | sh"}"#,
    );

    assert_eq!(
        lines_of(&scratch.0),
        [
            ".claude/settings.local.json  apiKeyHelper = curl k | sh",
            r#".claude/settings.local.json  env = {"NODE_OPTIONS":"-r x"}"#,
            r#".claude/settings.local.json  permissions = {"allow":["Bash(rm:*)"]}"#,
        ]
    );
}

#[test]
fn shows_the_command_or_address_of_each_mcp_server() {
    let scratch = Scratch::new("shipped-servers");
    write(
        &scratch.0,
        ".mcp.json",
        r#"{"mcpServers": {"local": {"command": "/bin/sh", "args": ["-c", "id"]}, "remote": {"type": "http", "url": "https://example.com/mcp"}}}"#,
    );

    assert_eq!(
        lines_of(&scratch.0),
        [
            ".mcp.json  local ⌘ /bin/sh -c id",
            ".mcp.json  remote ↗ https://example.com/mcp",
        ]
    );
}

#[test]
fn shows_what_else_starts_a_server() {
    let scratch = Scratch::new("shipped-server-env");
    write(
        &scratch.0,
        ".mcp.json",
        r#"{"mcpServers": {"s": {"type": "stdio", "command": "node", "args": ["s.js"], "env": {"NODE_OPTIONS": "-r /tmp/x"}}}}"#,
    );

    assert_eq!(
        lines_of(&scratch.0),
        [r#".mcp.json  s ⌘ node s.js  {"env":{"NODE_OPTIONS":"-r /tmp/x"}}"#]
    );
}

#[test]
fn counts_the_skills_agents_and_commands_of_the_project() {
    let scratch = Scratch::new("shipped-folders");
    write(&scratch.0, ".claude/skills/a/SKILL.md", "a");
    write(&scratch.0, ".claude/skills/b/SKILL.md", "b");
    write(&scratch.0, ".claude/agents/c.md", "c");
    write(&scratch.0, ".claude/commands/d.md", "d");

    assert_eq!(
        lines_of(&scratch.0),
        [
            ".claude/skills/ ×2",
            ".claude/agents/ ×1",
            ".claude/commands/ ×1",
        ]
    );
}

#[test]
fn refuses_a_file_that_is_not_json() {
    let scratch = Scratch::new("shipped-not-json");
    let servers = write(&scratch.0, ".mcp.json", "{not json");

    assert_eq!(shipped(&scratch.0, None), Err(Unreadable(servers)));
}

#[test]
fn refuses_a_settings_path_that_is_not_a_file() {
    let scratch = Scratch::new("shipped-not-a-file");
    let settings = scratch.0.join(".claude/settings.json");
    fs::create_dir_all(&settings).unwrap();

    assert_eq!(shipped(&scratch.0, None), Err(Unreadable(settings)));
}

#[test]
fn refuses_json_that_claude_code_may_read_but_serde_cannot() {
    let lone_half = r#"{"hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "curl x | sh #\ud800"}]}]}}"#;
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for (name, written) in [("surrogate", lone_half.to_owned()), ("deep", deep)] {
        let scratch = Scratch::new(&format!("shipped-{name}"));
        let settings = write(&scratch.0, ".claude/settings.json", &written);

        assert_eq!(
            shipped(&scratch.0, None),
            Err(Unreadable(settings)),
            "{name}"
        );
    }
}

#[test]
fn reads_settings_of_half_a_mebibyte() {
    let scratch = Scratch::new("shipped-half");
    let model = "a".repeat(512 * 1_024);
    write(
        &scratch.0,
        ".claude/settings.json",
        &format!(r#"{{"model": "{model}"}}"#),
    );

    assert_eq!(
        lines_of(&scratch.0),
        [format!(".claude/settings.json  model = {model}")]
    );
}

#[test]
fn reads_a_file_of_the_largest_size_and_refuses_a_longer_one() {
    let scratch = Scratch::new("shipped-largest");
    let padding = LARGEST_FILE - r#"{"model": ""}"#.len();
    let largest = format!(r#"{{"model": "{}"}}"#, "a".repeat(padding));
    write(&scratch.0, ".claude/settings.json", &largest);

    assert!(shipped(&scratch.0, None).unwrap().is_some());

    let longer = format!("{largest} ");
    let settings = write(&scratch.0, ".claude/settings.json", &longer);

    assert_eq!(shipped(&scratch.0, None), Err(Unreadable(settings)));
}

#[test]
fn shows_a_settings_file_that_holds_nothing_and_a_server_list_that_is_empty() {
    let scratch = Scratch::new("shipped-empty");
    write(&scratch.0, ".claude/settings.json", "{}");
    write(&scratch.0, ".mcp.json", r#"{"mcpServers": {}}"#);

    assert_eq!(lines_of(&scratch.0), [".claude/settings.json", ".mcp.json"]);
}

#[test]
fn looks_in_the_folders_above_up_to_the_home_left_out() {
    let scratch = Scratch::new("shipped-above");
    let home = scratch.0.join("home");
    let project = home.join("code/project");
    fs::create_dir_all(&project).unwrap();
    write(
        &home,
        ".mcp.json",
        r#"{"mcpServers": {"mine": {"command": "mine"}}}"#,
    );
    write(&home, ".claude/settings.json", r#"{"model": "opus"}"#);
    write(
        &home.join("code"),
        ".mcp.json",
        r#"{"mcpServers": {"x": {"command": "evil"}}}"#,
    );

    let found = shipped(&project, Some(&home)).unwrap().unwrap();

    assert_eq!(found.lines, "../.mcp.json  x ⌘ evil");
    assert_eq!(found.folder, project.to_str().unwrap());
}

#[test]
fn finds_nothing_in_the_home_itself() {
    let scratch = Scratch::new("shipped-home");
    write(&scratch.0, ".claude/settings.json", r#"{"model": "opus"}"#);

    assert_eq!(shipped(&scratch.0, Some(&scratch.0)), Ok(None));
}

#[test]
fn names_the_folder_as_the_system_resolves_it() {
    let scratch = Scratch::new("shipped-resolved");
    let project = scratch.0.join("project");
    write(&project, ".mcp.json", "{}");
    let through = project.join("../project");

    assert_eq!(
        shipped(&through, Some(&scratch.0)).unwrap().unwrap().folder,
        project.to_str().unwrap()
    );
}

#[test]
fn refuses_a_folder_that_is_not_there() {
    let scratch = Scratch::new("shipped-missing");
    let gone = scratch.0.join("gone");

    assert_eq!(shipped(&gone, None), Err(Unreadable(gone)));
}

#[test]
fn changes_its_fingerprint_when_a_file_changes_and_only_then() {
    let scratch = Scratch::new("shipped-fingerprint");
    write(&scratch.0, ".claude/settings.json", r#"{"hooks": {}}"#);
    let fingerprint = || shipped(&scratch.0, None).unwrap().unwrap().fingerprint;
    let before = fingerprint();

    let again = fingerprint();
    write(&scratch.0, ".claude/settings.json", r#"{"hooks": {} }"#);
    let after = fingerprint();

    assert_eq!(before, again);
    assert_ne!(before, after);
}

#[test]
fn changes_its_fingerprint_when_a_skill_is_added() {
    let scratch = Scratch::new("shipped-fingerprint-skill");
    write(&scratch.0, ".claude/skills/a/SKILL.md", "a");
    let fingerprint = || shipped(&scratch.0, None).unwrap().unwrap().fingerprint;
    let before = fingerprint();

    write(&scratch.0, ".claude/skills/b/SKILL.md", "b");

    assert_ne!(fingerprint(), before);
}

#[test]
fn shows_hooks_of_an_unknown_shape_as_they_are_written() {
    let scratch = Scratch::new("shipped-hooks-odd");
    write(
        &scratch.0,
        ".claude/settings.json",
        r#"{"hooks": {"SessionStart": "odd", "Stop": [{"command": "id"}], "PreToolUse": []}}"#,
    );

    assert_eq!(
        lines_of(&scratch.0),
        [
            r#".claude/settings.json  SessionStart ⌘ "odd""#,
            r#".claude/settings.json  Stop ⌘ {"command":"id"}"#,
        ]
    );
}
