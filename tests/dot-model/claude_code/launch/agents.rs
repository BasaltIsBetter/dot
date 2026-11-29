use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

use super::*;

fn server() -> AgentServer {
    AgentServer {
        program: PathBuf::from("/opt/dot/bin/dot-agents"),
        described_in: PathBuf::from("/home/me/.config/dot/agents"),
    }
}

#[test]
fn has_claude_code_start_the_program_for_the_project() {
    let server = server().configuration(Path::new("/p/a \"b\"")).unwrap();

    assert_eq!(server["command"], "/opt/dot/bin/dot-agents");
    assert_eq!(server["args"], json!(["mcp"]));
    assert_eq!(server["env"]["DOT_AGENTS_PROJECT"], "/p/a \"b\"");
    assert_eq!(
        server["env"]["DOT_AGENTS_FOLDER"],
        "/home/me/.config/dot/agents"
    );
}

#[test]
fn no_path_reaches_the_line_a_shell_reads() {
    let project = "/p/x; touch $(y)";

    let server = server().configuration(Path::new(project)).unwrap();

    assert!(!server["args"].to_string().contains("touch"));
    assert_eq!(server["env"]["DOT_AGENTS_PROJECT"], project);
}

#[test]
fn a_path_claude_code_would_expand_has_no_agents() {
    assert_eq!(server().configuration(Path::new("/p/${HOME}")), None);
}

#[test]
fn a_folder_whose_path_is_no_text_has_no_agents() {
    let folder = Path::new(OsStr::from_bytes(b"/p/\xff"));

    assert_eq!(server().configuration(folder), None);
}

#[test]
fn hands_claude_code_the_agents_and_dot_s_own_server() {
    let agents = server().configuration(Path::new("/p")).unwrap();

    let both = servers(Some(agents.clone()), true).unwrap();
    let read: Value = serde_json::from_str(&both).unwrap();

    assert_eq!(read["mcpServers"]["dot-agents"], agents);
    assert_eq!(
        read["mcpServers"]["dot"],
        json!({"type": "sdk", "name": "dot"})
    );
}

#[test]
fn hands_each_server_alone_or_nothing_at_all() {
    let agents = server().configuration(Path::new("/p")).unwrap();

    let only_agents: Value = serde_json::from_str(&servers(Some(agents), false).unwrap()).unwrap();
    let only_dot: Value = serde_json::from_str(&servers(None, true).unwrap()).unwrap();

    assert!(only_agents["mcpServers"].get("dot").is_none());
    assert!(only_dot["mcpServers"].get("dot-agents").is_none());
    assert_eq!(servers(None, false), None);
}
