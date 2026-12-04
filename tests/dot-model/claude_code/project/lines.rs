use super::*;

#[test]
fn shows_a_long_line_whole_and_hides_control_characters() {
    let long = "a".repeat(5_000);

    let shown = one_line(&format!("x\u{1b}[2J{long}\ny"));

    assert_eq!(shown, format!("x [2J{long} y"));
    assert_eq!(one_line("short"), "short");
}

#[test]
fn shows_every_line() {
    let lines: Vec<String> = (0..500).map(|index| index.to_string()).collect();

    let shown = joined(&lines);

    assert_eq!(shown.lines().count(), 500);
    assert_eq!(shown.lines().last(), Some("499"));
}

#[test]
fn shows_a_server_that_is_not_an_object_as_it_is_written() {
    assert_eq!(started_by(&serde_json::json!("odd")), " ⌘ \"odd\"");
    assert_eq!(started_by(&serde_json::json!({"command": 7})), " ⌘ 7");
}

#[test]
fn shows_a_hook_without_a_command_as_it_is_written() {
    let matchers = serde_json::json!([{"hooks": [{"type": "prompt", "prompt": "hi"}]}]);

    assert_eq!(
        hook_commands(&matchers),
        [r#"{"prompt":"hi","type":"prompt"}"#]
    );
}

#[test]
fn shows_settings_that_are_not_an_object_and_hooks_that_are_not_either() {
    let mut lines = Vec::new();

    settings_lines("s", &serde_json::json!(["x"]), &mut lines);
    settings_lines(
        "t",
        &serde_json::json!({"hooks": "curl x | sh"}),
        &mut lines,
    );

    assert_eq!(lines, [r#"s  ["x"]"#, r#"t  hooks = "curl x | sh""#]);
}

#[test]
fn shows_an_empty_file_or_server_list_by_its_name() {
    let mut lines = Vec::new();

    settings_lines("s", &serde_json::json!({}), &mut lines);
    settings_lines("h", &serde_json::json!({"hooks": {"Stop": []}}), &mut lines);
    server_lines("m", &serde_json::json!({"mcpServers": {}}), &mut lines);
    server_lines("n", &serde_json::json!({}), &mut lines);

    assert_eq!(lines, ["s", "h", "m", "n"]);
}
