use serde_json::json;

use super::*;
use crate::tool::tests::FakeToolbox;

pub(crate) fn request(tool: &str, input: Value) -> ControlRequest {
    ControlRequest {
        request_id: Value::from("req-1"),
        request: Request {
            subtype: CAN_USE_TOOL.to_owned(),
            tool_name: tool.to_owned(),
            input,
            tool_use_id: "toolu_1".to_owned(),
            ..Request::default()
        },
    }
}

fn action(tool: &str, input: Value) -> Action {
    request(tool, input)
        .permission(&FakeToolbox::in_folder("/project"))
        .unwrap()
        .action
}

fn owned(text: &str) -> String {
    text.to_owned()
}

#[test]
fn asks_about_what_each_tool_of_claude_code_would_do() {
    let actions = [
        (
            "Bash",
            json!({"command": "rm -rf build"}),
            Action::Run {
                command: owned("rm -rf build"),
            },
        ),
        (
            "Write",
            json!({"file_path": "/project/a.rs"}),
            Action::Change {
                path: owned("a.rs"),
            },
        ),
        (
            "Edit",
            json!({"file_path": "/project/src/b.rs"}),
            Action::Change {
                path: owned("src/b.rs"),
            },
        ),
        (
            "MultiEdit",
            json!({"file_path": "/etc/hosts"}),
            Action::ChangeOutside {
                path: owned("/etc/hosts"),
            },
        ),
        (
            "NotebookEdit",
            json!({"notebook_path": "/project/n.ipynb"}),
            Action::Change {
                path: owned("n.ipynb"),
            },
        ),
        (
            "Read",
            json!({"file_path": "/etc/passwd"}),
            Action::ReadOutside {
                path: owned("/etc/passwd"),
            },
        ),
        (
            "Glob",
            json!({"path": "/Users"}),
            Action::ReadOutside {
                path: owned("/Users"),
            },
        ),
        (
            "Grep",
            json!({"path": "/var"}),
            Action::ReadOutside {
                path: owned("/var"),
            },
        ),
    ];

    for (tool, input, expected) in actions {
        assert_eq!(action(tool, input), expected, "{tool}");
    }
}

#[test]
fn asks_about_the_web_the_agents_and_every_other_tool_with_its_input() {
    let actions = [
        (
            "WebFetch",
            json!({"url": "https://a.b"}),
            Action::Fetch {
                url: owned("https://a.b"),
            },
        ),
        (
            "WebSearch",
            json!({"query": "rust"}),
            Action::SearchWeb {
                query: owned("rust"),
            },
        ),
        (
            "Agent",
            json!({"description": "look around"}),
            Action::Use {
                tool: owned("Agent"),
                input: String::new(),
            },
        ),
        (
            "Write",
            json!({}),
            Action::Use {
                tool: owned("Write"),
                input: owned("{}"),
            },
        ),
        (
            "Monitor",
            json!({"command": "npm run dev"}),
            Action::Run {
                command: owned("npm run dev"),
            },
        ),
        (
            "PowerShell",
            json!({"command": "Remove-Item x"}),
            Action::Run {
                command: owned("Remove-Item x"),
            },
        ),
        (
            "REPL",
            json!({"code": "require('fs')"}),
            Action::Run {
                command: owned("require('fs')"),
            },
        ),
        (
            "mcp__github__create_issue",
            json!({"title": "a"}),
            Action::Use {
                tool: owned("mcp__github__create_issue"),
                input: owned(r#"{"title":"a"}"#),
            },
        ),
    ];

    for (tool, input, expected) in actions {
        assert_eq!(action(tool, input), expected, "{tool}");
    }
}

#[test]
fn judges_inside_the_project_only_a_plain_absolute_path() {
    for path in [
        "~/.zshenv",
        "~/Library/LaunchAgents/x.plist",
        "~",
        "src/a.rs",
        " /project/a.rs",
        "/project/a.rs ",
        "/project/a.rs\n",
    ] {
        assert_eq!(
            action("Write", json!({ "file_path": path })),
            Action::ChangeOutside { path: owned(path) },
            "{path:?}"
        );
    }
    assert_eq!(
        action("Edit", json!({"file_path": "/project/src/a.rs"})),
        Action::Change {
            path: owned("src/a.rs"),
        }
    );
}

#[test]
fn asks_as_the_tool_call_that_wants_it() {
    let permission = request("Bash", json!({"command": "ls"}))
        .permission(&FakeToolbox::without_folder())
        .unwrap();

    assert_eq!(permission.tool_id, "toolu_1");
}

#[test]
fn asks_nothing_for_another_kind_of_request() {
    let mut other = request("Bash", json!({}));
    other.request.subtype = "hook_callback".to_owned();

    assert_eq!(other.permission(&FakeToolbox::without_folder()), None);
}
