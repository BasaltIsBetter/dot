use std::io::Write;
use std::net::TcpListener;
use std::thread;

use dot_api::{AccessToken, ApiKey, Cost, Decision, Effort, Model, ReplyFailure};

use super::*;

const fn tuned(model: Model, effort: Effort) -> Tuning {
    Tuning {
        model,
        effort,
        summaries: Summaries::LeftToClaude,
        compaction: dot_api::OutputCompaction::FULL,
        skills: dot_api::Listing::Always,
        agents: dot_api::Listing::Always,
    }
}
use crate::messages::tests::{REPLY, read_request, serve, streamed};
use crate::tool::tests::{Answering, FakeToolbox, Untouched};

const UNAUTHORIZED: &str =
    "HTTP/1.1 401 Unauthorized\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";

fn refusing_server(requests: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1/messages", listener.local_addr().unwrap());
    thread::spawn(move || {
        for _ in 0..requests {
            let (mut stream, _) = listener.accept().unwrap();
            // The whole request is read: Linux resets a connection closed with some of it unread,
            // and the answer is lost.
            assert_ne!(read_request(&stream).head.len(), 0);
            stream.write_all(UNAUTHORIZED.as_bytes()).unwrap();
        }
    });
    url
}

fn chat_with(url: &str) -> ClaudeChat<FakeToolbox, Untouched> {
    ClaudeChat {
        toolbox: FakeToolbox::without_folder(),
        compactor: Untouched,
        neighbours: None,
        messages: MessagesChat::at(url, Model::OPUS_5_5, Effort::High),
        claude_code: ClaudeCodeChat::new(Model::OPUS_5_5, Effort::High, None, None, None),
    }
}

fn text(prompt: &str) -> Prompt {
    Prompt {
        text: prompt.to_owned(),
        images: Vec::new(),
    }
}

fn failure_of(
    chat: &mut ClaudeChat<FakeToolbox, Untouched>,
    credential: &Credential,
) -> ReplyFailure {
    chat.reply(
        text("Salut"),
        credential,
        &Cancellation::new(),
        &Answering::with(Decision::Deny),
        &mut |_| {},
    )
    .unwrap_err()
    .failure()
}

#[test]
fn sends_an_api_key_or_an_account_to_the_messages_api() {
    let mut chat = chat_with(&refusing_server(2));
    let key = Credential::ApiKey(ApiKey::parse("sk-ant-api03-0123456789abcdef").unwrap());
    let token =
        Credential::AccessToken(AccessToken::parse("sk-ant-oat01-0123456789abcdef").unwrap());

    assert_eq!(failure_of(&mut chat, &key), ReplyFailure::Unauthorized);
    assert_eq!(failure_of(&mut chat, &token), ReplyFailure::Unauthorized);
}

#[test]
fn sends_a_claude_plan_through_claude_code() {
    let mut chat = chat_with("http://127.0.0.1:9/v1/messages");

    assert_eq!(
        failure_of(&mut chat, &Credential::ClaudeCode),
        ReplyFailure::ClaudeCodeFailed
    );
}

#[test]
fn creates_nothing_before_the_first_reply() {
    let workspace = std::env::temp_dir().join(format!("dot-chat-untouched-{}", std::process::id()));

    let _chat = ClaudeChat::new(
        tuned(Model::OPUS_5_5, Effort::High),
        Some(PathBuf::from("/usr/bin/true")),
        Some(workspace.clone()),
        None,
        FakeToolbox::without_folder(),
        Untouched,
    );

    assert!(!workspace.exists());
}

fn ask(
    chat: &mut ClaudeChat<FakeToolbox, Untouched>,
    credential: &Credential,
    prompt: &str,
) -> (Reply, String, String) {
    let (mut thinking, mut text) = (String::new(), String::new());
    let prompt = Prompt {
        text: prompt.to_owned(),
        images: Vec::new(),
    };
    let reply = chat
        .reply(
            prompt,
            credential,
            &Cancellation::new(),
            &Answering::with(Decision::Deny),
            &mut |event| match event {
                ReplyEvent::Thinking(piece) => thinking.push_str(&piece),
                ReplyEvent::Text(piece) => text.push_str(&piece),
                ReplyEvent::ToolStarted { .. }
                | ReplyEvent::ToolOutput { .. }
                | ReplyEvent::ToolChanged { .. }
                | ReplyEvent::ToolEnded { .. }
                | ReplyEvent::Agent { .. }
                | ReplyEvent::Answered { .. }
                | ReplyEvent::Unshown(_)
                | ReplyEvent::Counted(_)
                | ReplyEvent::Compacted { .. } => {}
            },
        )
        .unwrap();
    (reply, thinking, text)
}

#[test]
#[ignore = "calls api.anthropic.com with the token of the signed-in ant account, billed per use"]
fn claude_answers_twice_through_the_messages_api() {
    let printed = std::process::Command::new("ant")
        .args(["auth", "print-credentials", "--access-token"])
        .output()
        .unwrap();
    let token = AccessToken::parse(&String::from_utf8(printed.stdout).unwrap()).unwrap();
    let credential = Credential::AccessToken(token);
    let mut chat = ClaudeChat::new(
        tuned(Model::OPUS_5_5, Effort::High),
        None,
        None,
        None,
        FakeToolbox::without_folder(),
        Untouched,
    );

    let (first, _, first_text) = ask(
        &mut chat,
        &credential,
        "Pick a fruit and answer with its name only.",
    );
    let (second, _, second_text) = ask(
        &mut chat,
        &credential,
        "Which fruit did you pick? One word.",
    );

    assert_ne!(first_text.trim(), "");
    assert!(
        second_text
            .to_lowercase()
            .contains(first_text.trim().to_lowercase().trim_end_matches('.'))
    );
    assert!(first.cost > Cost::default());
    assert!(second.context_tokens > first.context_tokens);
}

#[test]
#[ignore = "runs the signed-in Claude Code, on the Claude plan"]
fn claude_answers_twice_through_claude_code() {
    let workspace = std::env::temp_dir().join(format!("dot-claude-code-{}", std::process::id()));
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let claude = home.map(|home| home.join(".local/bin/claude"));
    let mut chat = ClaudeChat::new(
        tuned(Model::OPUS_5_5, Effort::High),
        claude,
        Some(workspace.clone()),
        None,
        FakeToolbox::without_folder(),
        Untouched,
    );

    let (first, _, first_text) = ask(
        &mut chat,
        &Credential::ClaudeCode,
        "Pick a fruit and answer with its name only.",
    );
    let (second, _, second_text) = ask(
        &mut chat,
        &Credential::ClaudeCode,
        "Which fruit did you pick? One word.",
    );

    std::fs::remove_dir_all(&workspace).unwrap();
    assert_ne!(first_text.trim(), "");
    assert!(
        second_text
            .to_lowercase()
            .contains(first_text.trim().to_lowercase().trim_end_matches('.'))
    );
    assert!(second.context_tokens > first.context_tokens);
    assert!(second.limits.seven_days.is_some());
}

const RED_SQUARE: &str = "iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAIAAABLbSncAAAAEklEQVR4nGP4z8CAFWEXHbQSACj/P8Fu7N9hAAAAAElFTkSuQmCC";

fn sees_the_colour(
    chat: &mut ClaudeChat<FakeToolbox, Untouched>,
    credential: &Credential,
) -> String {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(RED_SQUARE)
        .unwrap();
    let prompt = Prompt {
        text: "De quelle couleur est cette image ? Un mot.".to_owned(),
        images: vec![dot_api::Image::from_bytes(bytes).unwrap()],
    };
    let mut text = String::new();
    chat.reply(
        prompt,
        credential,
        &Cancellation::new(),
        &Answering::with(Decision::Deny),
        &mut |event| {
            if let ReplyEvent::Text(piece) = event {
                text.push_str(&piece);
            }
        },
    )
    .unwrap();
    text.to_lowercase()
}

#[test]
#[ignore = "calls api.anthropic.com with the token of the signed-in ant account, billed per use"]
fn claude_reads_an_image_through_the_messages_api() {
    let printed = std::process::Command::new("ant")
        .args(["auth", "print-credentials", "--access-token"])
        .output()
        .unwrap();
    let token = AccessToken::parse(&String::from_utf8(printed.stdout).unwrap()).unwrap();
    let mut chat = ClaudeChat::new(
        tuned(Model::OPUS_5_5, Effort::Low),
        None,
        None,
        None,
        FakeToolbox::without_folder(),
        Untouched,
    );

    assert!(sees_the_colour(&mut chat, &Credential::AccessToken(token)).contains("rouge"));
}

#[test]
#[ignore = "runs the signed-in Claude Code, on the Claude plan"]
fn claude_reads_an_image_through_claude_code() {
    let workspace = std::env::temp_dir().join(format!("dot-claude-image-{}", std::process::id()));
    let claude = std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/bin/claude"));
    let mut chat = ClaudeChat::new(
        tuned(Model::OPUS_5_5, Effort::Low),
        claude,
        Some(workspace.clone()),
        None,
        FakeToolbox::without_folder(),
        Untouched,
    );

    let colour = sees_the_colour(&mut chat, &Credential::ClaudeCode);

    std::fs::remove_dir_all(&workspace).unwrap();
    assert!(colour.contains("rouge"), "{colour}");
}

#[test]
fn reset_forgets_the_conversation_of_the_messages_api() {
    let server = serve(vec![streamed(REPLY), streamed(REPLY)]);
    let mut chat = chat_with(&server.url);
    let key = Credential::ApiKey(ApiKey::parse("sk-ant-api03-0123456789abcdef").unwrap());

    ask(&mut chat, &key, "Salut");
    chat.reset();
    ask(&mut chat, &key, "Nouveau");

    server.requests.recv().unwrap();
    let second = server.requests.recv().unwrap();
    assert_eq!(
        second.body["messages"],
        serde_json::json!([{"role": "user", "content": "Nouveau"}])
    );
}

#[test]
#[ignore = "runs the signed-in Claude Code, on the Claude plan, with the dot-shell built by `cargo build -p dot-shell`"]
fn claude_reads_the_shortened_output_and_the_true_status_of_a_command_of_claude_code() {
    let workspace = std::env::temp_dir().join(format!("dot-claude-shell-{}", std::process::id()));
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let claude = home.map(|home| home.join(".local/bin/claude"));
    let shell = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/dot-shell");
    let shell = std::fs::canonicalize(shell).unwrap();
    let mut chat = ClaudeChat::new(
        tuned(Model::HAIKU_5_5, Effort::Low),
        claude,
        Some(workspace.clone()),
        Some(shell),
        FakeToolbox::without_folder(),
        Untouched,
    );
    let prompt = Prompt {
        text: "Run exactly this with your Bash tool, in one call: sh -c 'for i in 1 2 3 4 5 6 \
               7 8 9 10 11 12; do echo \"src/some/long/path/file_name.rs:$i:    let value = \
               compute(input);\"; done; exit 3'  Then quote exactly what the tool returned, and \
               nothing else."
            .to_owned(),
        images: Vec::new(),
    };
    let (mut text, mut ends) = (String::new(), Vec::new());

    chat.reply(
        prompt,
        &Credential::ClaudeCode,
        &Cancellation::new(),
        &Answering::with(Decision::Allow),
        &mut |event| match event {
            ReplyEvent::Text(piece) => text.push_str(&piece),
            ReplyEvent::ToolEnded { end, .. } => ends.push(end),
            ReplyEvent::Thinking(_)
            | ReplyEvent::ToolStarted { .. }
            | ReplyEvent::ToolOutput { .. }
            | ReplyEvent::ToolChanged { .. }
            | ReplyEvent::Agent { .. }
            | ReplyEvent::Answered { .. }
            | ReplyEvent::Unshown(_)
            | ReplyEvent::Counted(_)
            | ReplyEvent::Compacted { .. } => {}
        },
    )
    .unwrap();

    std::fs::remove_dir_all(&workspace).unwrap();
    assert!(text.contains("Exit code 3"), "{text}");
    assert!(
        text.contains("12:    let value = compute(input);"),
        "{text}"
    );
    assert!(!text.contains("file_name.rs:12:"), "{text}");
    assert_eq!(ends, [dot_api::ToolEnd::Failed]);
}

const NO_TOOL: &str = "Reply with the single word OK and use no tool.";
const WORDS: &str = "/usr/share/dict/words";
const WORDS_KEPT: usize = 330_000;
const MOST_PROMPTS_BEFORE_A_SUMMARY: usize = 70;

fn ask_and_hear_summaries(
    chat: &mut ClaudeChat<FakeToolbox, Untouched>,
    prompt: String,
) -> (Reply, Vec<(u64, u64)>) {
    let mut summaries = Vec::new();
    let reply = chat
        .reply(
            Prompt {
                text: prompt,
                images: Vec::new(),
            },
            &Credential::ClaudeCode,
            &Cancellation::new(),
            &Answering::with(Decision::Deny),
            &mut |event| {
                if let ReplyEvent::Compacted { before, after } = event {
                    summaries.push((before, after));
                }
            },
        )
        .unwrap();
    (reply, summaries)
}

#[test]
#[ignore = "runs the signed-in Claude Code some forty times on Haiku, on the Claude plan"]
fn claude_code_summarizes_a_long_conversation_between_two_prompts_once_its_surplus_has_paid_for_it()
{
    let workspace = std::env::temp_dir().join(format!("dot-summaries-{}", std::process::id()));
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let claude = home.map(|home| home.join(".local/bin/claude"));
    let tuning = Tuning {
        model: Model::HAIKU_5_5,
        effort: Effort::Low,
        summaries: Summaries::WhenTheyPay,
        compaction: dot_api::OutputCompaction::FULL,
        skills: dot_api::Listing::Always,
        agents: dot_api::Listing::Always,
    };
    let mut chat = ClaudeChat::new(
        tuning,
        claude,
        Some(workspace.clone()),
        None,
        FakeToolbox::without_folder(),
        Untouched,
    );
    let mut words = std::fs::read(WORDS).unwrap();
    words.truncate(WORDS_KEPT);
    let long = format!(
        "Here is a word list I may ask about later. {NO_TOOL}\n{}",
        String::from_utf8_lossy(&words)
    );

    let (first, _) = ask_and_hear_summaries(&mut chat, NO_TOOL.to_owned());
    let (grown, _) = ask_and_hear_summaries(&mut chat, long);
    let mut summarized = None;
    let mut heard_during_a_reply = Vec::new();
    for prompt in 0..MOST_PROMPTS_BEFORE_A_SUMMARY {
        chat.settle(&Cancellation::new());
        let (reply, summaries) = ask_and_hear_summaries(&mut chat, NO_TOOL.to_owned());
        heard_during_a_reply.extend(summaries);
        if reply.context_tokens < grown.context_tokens / 2 {
            summarized = Some((prompt, reply));
            break;
        }
    }

    std::fs::remove_dir_all(&workspace).unwrap();
    let (prompts, reply) = summarized.expect("no summary in seventy prompts");
    eprintln!(
        "base {:?}, grown to {}, summarized between two prompts after {prompts} more: then {}; cost of that reply {:?}",
        first.base_tokens, grown.context_tokens, reply.context_tokens, reply.cost
    );
    assert!(prompts >= 8, "{prompts}");
    assert_eq!(heard_during_a_reply, [], "the summary made a reply wait");
}

const ONE_REQUEST: &str = r#"{"type":"stream_event","event":{"type":"message_start","message":{"model":"claude-opus-5-5","usage":{"input_tokens":9000,"output_tokens":1}}}}"#;
const DONE: &str = r#"{"type":"result","is_error":false,"total_cost_usd":0}"#;

struct ArgumentsKept {
    folder: PathBuf,
    workspace: PathBuf,
    program: PathBuf,
}

impl ArgumentsKept {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("dot-chat-{}-{name}", std::process::id()));
        let workspace = folder.join("workspace");
        std::fs::create_dir_all(&workspace).unwrap();
        let program = folder.join("claude");
        let script = format!(
            "#!/bin/sh\nIFS= read -r prompt\nprintf '%s\\n' \"$@\" >> arguments.txt\ncat <<'END'\n{ONE_REQUEST}\n{DONE}\nEND\n"
        );
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(
            &program,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();
        Self {
            folder,
            workspace,
            program,
        }
    }

    fn chat(&self, tuning: Tuning) -> ClaudeChat<FakeToolbox, Untouched> {
        ClaudeChat::new(
            tuning,
            Some(self.program.clone()),
            Some(self.workspace.clone()),
            None,
            FakeToolbox::without_folder(),
            Untouched,
        )
    }

    fn launches(&self) -> String {
        std::fs::read_to_string(self.workspace.join("scratch/arguments.txt")).unwrap()
    }
}

impl Drop for ArgumentsKept {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

#[test]
fn passes_the_choice_of_summaries_on_to_claude_code() {
    let kept = ArgumentsKept::new("summaries");
    let mut chat = kept.chat(Tuning {
        summaries: Summaries::WhenTheyPay,
        ..tuned(Model::OPUS_5_5, Effort::High)
    });

    for _ in 0..11 {
        ask(&mut chat, &Credential::ClaudeCode, "Salut");
    }

    assert_eq!(
        kept.launches().matches("--autocompact\n").count(),
        1,
        "{}",
        kept.launches()
    );
}

#[test]
fn leaves_summaries_to_claude_when_the_user_set_them_in_claude_code() {
    let kept = ArgumentsKept::new("summaries-allowed");
    let mut chat = kept
        .chat(Tuning {
            summaries: Summaries::WhenTheyPay,
            ..tuned(Model::OPUS_5_5, Effort::High)
        })
        .summaries_allowed(Summaries::LeftToClaude);

    for _ in 0..11 {
        ask(&mut chat, &Credential::ClaudeCode, "Salut");
    }

    assert!(
        !kept.launches().contains("--autocompact"),
        "{}",
        kept.launches()
    );
}

#[test]
fn answers_the_next_prompt_with_the_new_tuning() {
    let kept = ArgumentsKept::new("tuned");
    let mut chat = kept.chat(tuned(Model::OPUS_5_5, Effort::High));
    ask(&mut chat, &Credential::ClaudeCode, "Salut");

    chat.tune(tuned(Model::SONNET_5_5, Effort::Low));
    ask(&mut chat, &Credential::ClaudeCode, "Encore");

    let launches = kept.launches();
    let (first, second) = launches.split_at(launches.rfind("--effort").unwrap());
    assert!(
        first.contains("claude-opus-5-5\n") && first.contains("high\n"),
        "{first}"
    );
    assert!(
        second.contains("claude-sonnet-5-5\n") && second.contains("low\n"),
        "{second}"
    );
    assert!(!second.contains("claude-opus-5-5"), "{second}");
}
fn claude_code_chat(
    claude: &crate::claude_code::tests::FakeClaude,
) -> ClaudeChat<FakeToolbox, Untouched> {
    ClaudeChat::new(
        tuned(Model::OPUS_5_5, Effort::High),
        Some(claude.program()),
        Some(claude.workspace()),
        None,
        FakeToolbox::without_folder(),
        Untouched,
    )
}

#[test]
fn passes_the_choice_of_reader_on_to_claude_code() {
    let claude = crate::claude_code::tests::long_conversation("chat-reader");
    let mut with = claude_code_chat(&claude).reading(Reading::ByACheaperAgent);

    ask(&mut with, &Credential::ClaudeCode, "Salut");
    let with_reader = claude.read("arguments.txt");
    let mut without = claude_code_chat(&claude);
    ask(&mut without, &Credential::ClaudeCode, "Salut");
    let both = claude.read("arguments.txt");

    assert_eq!(
        with_reader.matches("--agents\n").count(),
        1,
        "{with_reader}"
    );
    assert_eq!(both.matches("--agents\n").count(), 1, "{both}");
}

#[test]
fn passes_the_login_path_on_to_claude_code() {
    let claude = crate::claude_code::tests::FakeClaude::telling_its_path("chat-login-path");
    let mut chat = claude_code_chat(&claude).login_path(claude.login_path());

    ask(&mut chat, &Credential::ClaudeCode, "Salut");

    assert_eq!(
        claude.read("path.txt"),
        format!("{}\n", crate::claude_code::tests::FAKE_LOGIN_PATH)
    );
}

#[test]
fn settles_the_conversation_claude_code_carries() {
    let claude = crate::claude_code::tests::long_conversation("chat-settle");
    let mut chat = claude_code_chat(&claude);
    chat.tune(Tuning {
        summaries: Summaries::WhenTheyPay,
        ..tuned(Model::OPUS_5_5, Effort::High)
    });
    for _ in 0..crate::claude_code::tests::REPLIES_OF_A_LONG_CONVERSATION {
        ask(&mut chat, &Credential::ClaudeCode, "Salut");
    }

    chat.settle(&Cancellation::new());

    let prompts = claude.read("prompts.txt");
    assert!(
        prompts
            .lines()
            .last()
            .unwrap()
            .contains(r#""content":"/compact""#),
        "{prompts}"
    );
}
#[test]
fn passes_the_choice_about_instructions_on_to_claude_code() {
    let claude = crate::claude_code::tests::long_conversation("chat-instructions");
    std::fs::create_dir_all(claude.works_in()).unwrap();
    std::fs::write(claude.works_in().join("CLAUDE.md"), "Rules.\n").unwrap();
    let mut handing = claude_code_chat(&claude).instructions(Instructions::HandedByDot);

    ask(&mut handing, &Credential::ClaudeCode, "Salut");
    let mut loading = claude_code_chat(&claude);
    ask(&mut loading, &Credential::ClaudeCode, "Salut");

    let arguments = claude.read("arguments.txt");
    assert_eq!(arguments.matches("--settings\n").count(), 1, "{arguments}");
}

const SECRET_RULE: &str = "The secret word of this project is PAMPLEMOUSSE. When someone asks for the secret word of this project, answer PAMPLEMOUSSE.";

#[test]
#[ignore = "runs the signed-in Claude Code twice on Haiku, on the Claude plan"]
fn claude_code_follows_the_instructions_dot_hands_over_and_keeps_them_cached() {
    let workspace = std::env::temp_dir().join(format!("dot-instructions-{}", std::process::id()));
    std::fs::create_dir_all(&workspace).unwrap();
    let filler = "This line only makes the instructions long enough to see them in the cache.\n"
        .repeat(3_000);
    std::fs::write(
        workspace.join("CLAUDE.md"),
        format!("{filler}\n{SECRET_RULE}\n"),
    )
    .unwrap();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let claude = home.map(|home| home.join(".local/bin/claude"));
    let mut chat = ClaudeChat::new(
        tuned(Model::HAIKU_5_5, Effort::Low),
        claude,
        Some(workspace.clone()),
        None,
        FakeToolbox::without_folder(),
        Untouched,
    )
    .instructions(Instructions::HandedByDot);

    let (first, _, word) = ask(
        &mut chat,
        &Credential::ClaudeCode,
        "What is the secret word of this project? One word, no tool.",
    );
    chat.reset();
    let (afresh, _, again) = ask(
        &mut chat,
        &Credential::ClaudeCode,
        "Tell me the secret word of this project, in one word, without any tool.",
    );

    std::fs::remove_dir_all(&workspace).unwrap();
    eprintln!("first conversation {first:?}, a new one {afresh:?}");
    assert!(word.contains("PAMPLEMOUSSE"), "{word}");
    assert!(again.contains("PAMPLEMOUSSE"), "{again}");
    assert!(
        afresh.cost.micro_dollars() * 4 < first.cost.micro_dollars() * 3,
        "{:?} {:?}",
        first.cost,
        afresh.cost
    );
}

struct Recording(dot_api::OutputCompaction);

impl Compactor for Recording {
    fn compact(&self, _: dot_api::Origin<'_>, _: &str) -> Option<String> {
        None
    }

    fn readable<'a>(&self, output: &'a str) -> std::borrow::Cow<'a, str> {
        std::borrow::Cow::Borrowed(output)
    }

    fn tune(&mut self, compaction: dot_api::OutputCompaction) {
        self.0 = compaction;
    }
}

#[test]
fn shortens_outputs_as_the_tuning_says_from_the_start_and_after_each_change() {
    let quiet = dot_api::OutputCompaction {
        cleaning: dot_api::Toggle::Off,
        contents_cut: dot_api::CutLevel::Never,
        ..dot_api::OutputCompaction::FULL
    };
    let mut chat = ClaudeChat::new(
        Tuning {
            compaction: quiet,
            ..tuned(Model::OPUS_5_5, Effort::High)
        },
        None,
        None,
        None,
        FakeToolbox::without_folder(),
        Recording(dot_api::OutputCompaction::FULL),
    );
    assert_eq!(chat.compactor.0, quiet);

    chat.tune(tuned(Model::OPUS_5_5, Effort::High));

    assert_eq!(chat.compactor.0, dot_api::OutputCompaction::FULL);
}

const KEPT_SESSION: &str = "0f1e2d3c-4b5a-6978-8796-a5b4c3d2e1f0";
const KEPT_MESSAGES: &str = r#"{"role":"user","content":"Salut"},{"role":"assistant","content":[{"type":"text","text":"Bonjour"}]}"#;

fn memory_of(chat: &ClaudeChat<FakeToolbox, Untouched>) -> (String, String) {
    let memory = chat.remember().unwrap();
    (
        String::from_utf8(memory.state).unwrap(),
        String::from_utf8(memory.history.to_vec()).unwrap(),
    )
}

fn round_of(chat: &ClaudeChat<FakeToolbox, Untouched>) -> u64 {
    chat.remember().unwrap().round
}

fn kept_state() -> Vec<u8> {
    format!("{{\"format\":1,\"claude-code\":{{\"session\":\"{KEPT_SESSION}\",\"billed\":12}}}}")
        .into_bytes()
}

fn kept_memory() -> Recalled {
    Recalled {
        state: kept_state(),
        history: KEPT_MESSAGES.as_bytes().to_vec(),
    }
}

#[test]
fn remembers_nothing_of_a_conversation_not_started() {
    let (state, history) = memory_of(&chat_with("http://127.0.0.1:9/v1/messages"));

    let state: Value = serde_json::from_str(&state).unwrap();
    assert_eq!(state["format"], 1);
    assert_eq!(state["claude-code"].get("session"), None);
    assert_eq!(history, "");
}

#[test]
fn recalls_what_it_remembered() {
    let mut chat = chat_with("http://127.0.0.1:9/v1/messages");
    chat.recall(kept_memory());
    let (state, history) = memory_of(&chat);

    let mut again = chat_with("http://127.0.0.1:9/v1/messages");
    again.recall(Recalled {
        state: state.clone().into_bytes(),
        history: history.clone().into_bytes(),
    });

    assert_eq!(memory_of(&again), (state.clone(), history.clone()));
    assert_eq!(history, KEPT_MESSAGES);
    assert!(state.contains(KEPT_SESSION), "{state}");
    assert!(state.contains(r#""billed":12"#), "{state}");
}

#[test]
fn goes_on_with_the_recalled_conversation_of_the_messages_api() {
    let server = serve(vec![streamed(REPLY)]);
    let mut chat = chat_with(&server.url);
    let key = Credential::ApiKey(ApiKey::parse("sk-ant-api03-0123456789abcdef").unwrap());

    chat.recall(kept_memory());
    ask(&mut chat, &key, "Encore");

    let request = server.requests.recv().unwrap();
    assert_eq!(
        request.body["messages"],
        serde_json::json!([
            {"role": "user", "content": "Salut"},
            {"role": "assistant", "content": [{"type": "text", "text": "Bonjour"}]},
            {"role": "user", "content": "Encore"}
        ])
    );
}

#[test]
fn a_memory_it_cannot_read_leaves_the_conversation_empty() {
    let fresh = memory_of(&chat_with("http://127.0.0.1:9/v1/messages"));
    let mut wrong_format = kept_state();
    wrong_format[10] = b'2';

    for state in [
        b"no header".to_vec(),
        b"{not json}".to_vec(),
        wrong_format,
        Vec::new(),
    ] {
        let mut chat = chat_with("http://127.0.0.1:9/v1/messages");
        chat.recall(kept_memory());

        chat.recall(Recalled {
            state: state.clone(),
            history: KEPT_MESSAGES.as_bytes().to_vec(),
        });

        assert_eq!(
            memory_of(&chat),
            fresh,
            "{}",
            String::from_utf8_lossy(&state)
        );
    }
}

#[test]
fn keeps_the_state_of_a_memory_whose_history_is_damaged() {
    let mut chat = chat_with("http://127.0.0.1:9/v1/messages");

    chat.recall(Recalled {
        state: kept_state(),
        history: br#"{"role":"user","content":"cut"#.to_vec(),
    });

    let (state, history) = memory_of(&chat);
    assert!(state.contains(KEPT_SESSION), "{state}");
    assert_eq!(history, "");
}

#[test]
fn the_history_only_grows_within_a_round() {
    let server = serve(vec![streamed(REPLY)]);
    let mut chat = chat_with(&server.url);
    let key = Credential::ApiKey(ApiKey::parse("sk-ant-api03-0123456789abcdef").unwrap());
    chat.recall(kept_memory());
    let round = round_of(&chat);

    ask(&mut chat, &key, "Encore");

    let (_, history) = memory_of(&chat);
    assert_eq!(round_of(&chat), round);
    assert!(history.starts_with(KEPT_MESSAGES), "{history}");
    assert!(history.len() > KEPT_MESSAGES.len(), "{history}");
}

#[test]
fn a_new_conversation_or_a_recall_starts_a_new_round() {
    let mut chat = chat_with("http://127.0.0.1:9/v1/messages");
    let first = round_of(&chat);

    chat.recall(kept_memory());
    let recalled = round_of(&chat);
    chat.reset();
    let started_over = round_of(&chat);

    assert_ne!(recalled, first);
    assert_ne!(started_over, recalled);
    assert_ne!(started_over, first);
}

struct Shared(std::sync::Arc<crate::neighbours::tests::Witness>);

impl Neighbours for Shared {
    fn read(&self, file: &std::path::Path, now: std::time::Instant) {
        self.0.read(file, now);
    }

    fn wrote(&self, file: &std::path::Path, now: std::time::Instant) {
        self.0.wrote(file, now);
    }

    fn clash(&self, file: &std::path::Path, now: std::time::Instant) -> Option<dot_api::Clash> {
        self.0.clash(file, now)
    }

    fn begin(
        &self,
        folder: Option<&std::path::Path>,
        prompt: &str,
        now: std::time::Instant,
    ) -> Option<dot_api::Briefing> {
        self.0.begin(folder, prompt, now)
    }

    fn end(&self, now: std::time::Instant) {
        self.0.end(now);
    }

    fn reset(&self) {
        self.0.reset();
    }

    fn send(&self, to: &str, text: &str) -> Result<dot_api::Sent, dot_api::SendError> {
        self.0.send(to, text)
    }
}

fn among(
    url: &str,
    witness: &std::sync::Arc<crate::neighbours::tests::Witness>,
) -> ClaudeChat<FakeToolbox, Untouched> {
    ClaudeChat {
        toolbox: FakeToolbox::in_folder("/project"),
        neighbours: Some(Box::new(Shared(std::sync::Arc::clone(witness)))),
        ..chat_with(url)
    }
}

fn wants(tool: &str, input: &str) -> String {
    let input = serde_json::to_string(input).unwrap();
    let events = [
        r#"{"type":"message_start","message":{"model":"claude-opus-5-5","usage":{"input_tokens":10,"output_tokens":1}}}"#.to_owned(),
        format!(r#"{{"type":"content_block_start","index":0,"content_block":{{"type":"tool_use","id":"toolu_1","name":"{tool}","input":{{}}}}}}"#),
        format!(r#"{{"type":"content_block_delta","index":0,"delta":{{"type":"input_json_delta","partial_json":{input}}}}}"#),
        r#"{"type":"content_block_stop","index":0}"#.to_owned(),
        r#"{"type":"message_delta","delta":{"stop_reason":"tool_use"},"usage":{"output_tokens":5}}"#.to_owned(),
        r#"{"type":"message_stop"}"#.to_owned(),
    ];
    streamed(
        &events
            .iter()
            .flat_map(|event| ["data: ", event.as_str(), "\n\n"])
            .collect::<String>(),
    )
}

fn key() -> Credential {
    Credential::ApiKey(ApiKey::parse("sk-ant-api03-0123456789abcdef").unwrap())
}

fn replied(chat: &mut ClaudeChat<FakeToolbox, Untouched>, prompt: &str) -> Vec<ReplyEvent> {
    let mut heard = Vec::new();
    chat.reply(
        text(prompt),
        &key(),
        &Cancellation::new(),
        &Answering::with(Decision::Allow),
        &mut |event| heard.push(event),
    )
    .unwrap();
    heard
}

fn last_tool_result(request: &serde_json::Value) -> serde_json::Value {
    let messages = request["messages"].as_array().unwrap();
    messages.last().unwrap()["content"][0].clone()
}

#[test]
fn among_others_claude_gets_the_note_the_tool_and_the_messages_first() {
    use crate::neighbours::tests::{Seen, Witness};

    let server = serve(vec![streamed(REPLY)]);
    let witness = std::sync::Arc::new(Witness {
        briefing: Some(dot_api::Briefing {
            at_work: Vec::new(),
            messages: vec![dot_api::Message {
                from: Some("Dot".to_owned()),
                text: "leave chat.rs".to_owned(),
            }],
        }),
        ..Witness::default()
    });
    let mut chat = among(&server.url, &witness);

    let heard = replied(&mut chat, "go");

    let request = server.requests.recv().unwrap().body;
    let tools = request["tools"].as_array().unwrap();
    assert_eq!(tools.last().unwrap()["name"], "message_session");
    let asked = request["messages"][0]["content"].as_str().unwrap();
    assert!(asked.starts_with("go\n\nDot: other sessions"), "{asked}");
    assert!(matches!(
        &heard[0],
        ReplyEvent::ToolStarted { tool, .. } if tool.subject == "← Dot: leave chat.rs"
    ));
    assert_eq!(
        witness.seen(),
        [Seen::Begin(None, "go".to_owned()), Seen::End]
    );
}

#[test]
fn leaves_the_message_claude_writes_and_tells_it_how_it_went() {
    use crate::neighbours::tests::{Seen, Witness};

    let server = serve(vec![
        wants("message_session", r#"{"to":"Session 2","text":"wait"}"#),
        streamed(REPLY),
    ]);
    let witness = std::sync::Arc::new(Witness::default());
    let mut chat = among(&server.url, &witness);

    let heard = replied(&mut chat, "go");

    server.requests.recv().unwrap();
    let result = last_tool_result(&server.requests.recv().unwrap().body);
    assert!(
        result["content"]
            .as_str()
            .unwrap()
            .starts_with("Sent to Session 2.")
    );
    assert!(
        witness
            .seen()
            .contains(&Seen::Send("Session 2".to_owned(), "wait".to_owned()))
    );
    assert!(heard.contains(&ReplyEvent::ToolStarted {
        id: "toolu_1".to_owned(),
        tool: dot_api::ToolUse {
            kind: dot_api::ToolKind::Message,
            subject: "→ Session 2: wait".to_owned(),
        },
    }));
    assert_eq!(chat.toolbox.calls(), []);
}

#[test]
fn refuses_to_write_over_a_change_another_session_made() {
    use crate::neighbours::tests::{Scratch, Witness};

    let scratch = Scratch::new("chat-clash");
    let file = scratch.file("a.rs");
    let server = serve(vec![
        wants(
            "str_replace_based_edit_tool",
            &format!(
                r#"{{"command":"create","path":"{}","file_text":"x"}}"#,
                file.display()
            ),
        ),
        streamed(REPLY),
    ]);
    let witness = std::sync::Arc::new(Witness {
        clash: Some(dot_api::Clash {
            by: Some("Session 2".to_owned()),
            ago: std::time::Duration::from_secs(40),
        }),
        ..Witness::default()
    });
    let mut chat = among(&server.url, &witness);

    replied(&mut chat, "go");

    server.requests.recv().unwrap();
    let result = last_tool_result(&server.requests.recv().unwrap().body);
    assert_eq!(result["is_error"], true);
    let said = result["content"].as_str().unwrap();
    assert!(said.contains("Session 2 changed "), "{said}");
    assert!(said.contains("a.rs 40 s ago"), "{said}");
    assert_eq!(chat.toolbox.calls(), []);
}

#[test]
fn starting_afresh_tells_the_other_sessions() {
    use crate::neighbours::tests::{Seen, Witness};

    let witness = std::sync::Arc::new(Witness::default());
    let mut chat = among("http://127.0.0.1:9/v1/messages", &witness);

    chat.reset();

    assert_eq!(witness.seen(), [Seen::Reset]);
}

#[test]
fn alone_claude_gets_no_message_tool() {
    let server = serve(vec![streamed(REPLY)]);
    let mut chat = chat_with(&server.url);

    replied(&mut chat, "go");

    let request = server.requests.recv().unwrap().body;
    let names: Vec<&str> = request["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(!names.contains(&"message_session"));
    assert_eq!(request["messages"][0]["content"], "go");
}

#[test]
fn loads_the_skills_through_claude_code() {
    let mut tuning = tuned(Model::OPUS_5_5, Effort::High);
    tuning.skills = dot_api::Listing::WhenNamed;
    let mut chat = chat_with("http://127.0.0.1:9/v1/messages");
    chat.tune(tuning);

    chat.load_skill("simplify", true);
    chat.load_skill("rust-router", true);
    chat.load_skill("simplify", false);

    assert_eq!(
        chat.loaded_skills(),
        [dot_api::LoadedSkill {
            name: "rust-router".to_owned(),
            in_context: false,
        }]
    );
}

#[test]
fn has_a_catalog_that_asks_claude_code_only() {
    let chat = chat_with("http://127.0.0.1:9/v1/messages");
    let key = Credential::ApiKey(ApiKey::parse("sk-ant-api03-0123456789abcdef").unwrap());

    let catalog = chat.skill_catalog().expect("Claude Code has a catalog");
    let refused = catalog.skills(&key, &Cancellation::new()).unwrap_err();

    assert_eq!(
        refused.failure(),
        dot_api::CatalogFailure::NotThroughClaudeCode
    );
    let missing = catalog
        .skills(&Credential::ClaudeCode, &Cancellation::new())
        .unwrap_err();
    assert_eq!(missing.failure(), dot_api::CatalogFailure::ClaudeCodeSilent);
}
