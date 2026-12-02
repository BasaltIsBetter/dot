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

    assert_eq!(shipped(&scratch.0, Some(&scratch.0)), None);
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
fn names_the_other_settings_of_the_project() {
    let scratch = Scratch::new("shipped-keys");
    write(
        &scratch.0,
        ".claude/settings.local.json",
        r#"{"permissions": {"allow": ["Bash(rm:*)"]}, "env": {"NODE_OPTIONS": "-r x"}}"#,
    );

    assert_eq!(
        lines_of(&scratch.0),
        [".claude/settings.local.json  env, permissions"]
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
fn shows_a_file_it_cannot_read_by_its_name_alone() {
    let scratch = Scratch::new("shipped-unreadable");
    write(&scratch.0, ".mcp.json", "{not json");
    fs::create_dir_all(scratch.0.join(".claude/settings.json")).unwrap();

    assert_eq!(lines_of(&scratch.0), [".claude/settings.json", ".mcp.json"]);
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

    let found = shipped(&project, Some(&home)).unwrap();

    assert_eq!(found.lines, "../.mcp.json  x ⌘ evil");
    assert_eq!(found.folder, project.to_str().unwrap());
}

#[test]
fn finds_nothing_in_the_home_itself() {
    let scratch = Scratch::new("shipped-home");
    write(&scratch.0, ".claude/settings.json", r#"{"model": "opus"}"#);

    assert_eq!(shipped(&scratch.0, Some(&scratch.0)), None);
}

#[test]
fn names_the_folder_as_the_system_resolves_it() {
    let scratch = Scratch::new("shipped-resolved");
    let project = scratch.0.join("project");
    write(&project, ".mcp.json", "{}");
    let through = project.join("../project");

    assert_eq!(
        shipped(&through, Some(&scratch.0)).unwrap().folder,
        project.to_str().unwrap()
    );
}

#[test]
fn finds_nothing_for_a_folder_that_is_not_there() {
    let scratch = Scratch::new("shipped-missing");

    assert_eq!(shipped(&scratch.0.join("gone"), None), None);
}

#[test]
fn changes_its_fingerprint_when_a_file_changes_and_only_then() {
    let scratch = Scratch::new("shipped-fingerprint");
    write(&scratch.0, ".claude/settings.json", r#"{"hooks": {}}"#);
    let before = shipped(&scratch.0, None).unwrap().fingerprint;

    let again = shipped(&scratch.0, None).unwrap().fingerprint;
    write(&scratch.0, ".claude/settings.json", r#"{"hooks": {} }"#);
    let after = shipped(&scratch.0, None).unwrap().fingerprint;

    assert_eq!(before, again);
    assert_ne!(before, after);
}

#[test]
fn changes_its_fingerprint_when_a_skill_is_added() {
    let scratch = Scratch::new("shipped-fingerprint-skill");
    write(&scratch.0, ".claude/skills/a/SKILL.md", "a");
    let before = shipped(&scratch.0, None).unwrap().fingerprint;

    write(&scratch.0, ".claude/skills/b/SKILL.md", "b");

    assert_ne!(shipped(&scratch.0, None).unwrap().fingerprint, before);
}

#[test]
fn cuts_a_long_line_and_hides_control_characters() {
    let long = "a".repeat(LONGEST_LINE + 10);
    let cut = one_line(&format!("x\u{1b}[2J{long}"));

    assert_eq!(cut.chars().count(), LONGEST_LINE);
    assert!(cut.starts_with("x [2J"));
    assert!(cut.ends_with('…'));
    assert_eq!(one_line("short"), "short");
    assert_eq!(
        one_line(&"b".repeat(LONGEST_LINE)),
        "b".repeat(LONGEST_LINE)
    );
}

#[test]
fn shows_the_first_lines_then_counts_the_others() {
    let lines: Vec<String> = (0..MOST_LINES + 3).map(|index| index.to_string()).collect();

    let shown = joined(&lines);

    assert_eq!(shown.lines().count(), MOST_LINES + 1);
    assert_eq!(shown.lines().last(), Some("… +3"));
    assert_eq!(joined(&lines[..MOST_LINES]).lines().count(), MOST_LINES);
}

#[test]
fn shows_a_server_that_is_not_an_object_as_it_is_written() {
    assert_eq!(started_by(&serde_json::json!("odd")), " ⌘ \"odd\"");
    assert_eq!(started_by(&serde_json::json!({"command": 7})), " ⌘ 7");
}

#[test]
fn shows_a_hook_without_a_command_as_it_is_written() {
    let matchers = serde_json::json!([{"hooks": [{"type": "prompt", "prompt": "hi"}]}]);

    let commands: Vec<String> = hook_commands(&matchers).collect();

    assert_eq!(commands, [r#"{"prompt":"hi","type":"prompt"}"#]);
}

#[test]
fn shows_a_settings_file_whose_hooks_hold_no_command() {
    let scratch = Scratch::new("shipped-hooks-empty");
    write(
        &scratch.0,
        ".claude/settings.json",
        r#"{"hooks": {"SessionStart": "odd"}}"#,
    );

    assert_eq!(lines_of(&scratch.0), [".claude/settings.json"]);
}
