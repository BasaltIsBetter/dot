# Development

**English** · [Français](fr/development.md) · [Español](es/development.md) · [Português](pt/development.md)

## Requirements

- macOS on Apple silicon or Intel, with a Metal GPU; or Linux under Wayland or X11, with a Vulkan
  or OpenGL driver (`mesa-vulkan-drivers` is enough, without a graphics card). Under X11,
  `libxkbcommon-x11` is needed too. An API key is kept by the desktop keyring (Secret Service:
  GNOME Keyring, KWallet…); without a keyring, as under WSL, sign in through Claude Code or `ant`.
- Rust: the version is pinned in `rust-toolchain.toml` (rustup installs it by itself).
- To connect: a Claude plan through [Claude Code](https://claude.com/claude-code), an Anthropic
  account through `ant`, or an Anthropic API key.

## Run

```bash
cargo run --release -- ~/my-project          # Dot opened on a folder
./crates/dot/macos/bundle.sh                 # the Mac app: target/release/bundle/macos/Dot.app
./crates/dot/linux/bundle.sh                 # the Linux archive: target/release/bundle/linux/*.tar.gz
```

Shortcuts: return sends, shift+return starts a new line, esc stops the reply, cmd+V pastes text or
an image, cmd+N starts a new conversation, ↑ and ↓ bring back the prompts already sent. Under
Linux, ctrl replaces cmd, and ctrl+Q quits.

With a Claude plan, Claude sees your skills and your agents only once you name them in a prompt:
`/name` for a skill, `@name` for an agent of Claude Code or of a container (`@name` finds a skill
too), from that prompt to the end of the conversation; the others cost no token. The Skills and
Agents settings bring back Claude Code's own way: all of them, at every request.

The log is written to `~/Library/Logs/Dot/dot.log` on Mac, to `~/.local/state/dot/dot.log` under
Linux (1 MiB at most, the previous one kept in `dot.log.1`); it never holds a key or a token.

## Check

```bash
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
cargo deny check
cargo bench -p dot-desktop --features bench    # criterion benches
```

Continuous integration (`.github/workflows/ci.yml`) runs the same checks on every push and pull
request. To contribute, see [`CONTRIBUTING.md`](../.github/CONTRIBUTING.md); to report a vulnerability,
[`SECURITY.md`](../.github/SECURITY.md).

## Layout

One crate per responsibility in `crates/`, their tests apart in `tests/<crate>/`:

| Crate | Role |
|---|---|
| `dot` | the binary: assembles the components, keeps the log |
| `dot-api` | shared contracts and types (conversation, tools, permissions, session, texts) |
| `dot-auth` | the connection to Claude |
| `dot-compact` | shortens what Claude reads from commands |
| `dot-container` | the agents that live in containers, and their `dot-agents` command |
| `dot-desktop` | the Mac and Linux app: window, conversation, status bar (winit + wgpu) |
| `dot-i18n` | the translations (Fluent, `crates/dot-i18n/locales/`) |
| `dot-model` | Claude's replies: Messages API or Claude Code |
| `dot-process` | the programs Dot starts (environment, group, stop, wait) and the bounded, line by line reading of what it reads from them |
| `dot-session` | a window's session: folder, git branch, usage; and what is kept between two launches |
| `dot-shell` | stands in for the shell of Claude Code's commands, to shorten what they print |
| `dot-tool` | Claude's tools on the machine |
| `dot-transcript` | the conversation as it is read, without window or GPU: history, line wrapping, motion |
