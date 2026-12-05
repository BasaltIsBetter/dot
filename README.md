# dot


<p align="center">
  <img src="docs/assets/logo.svg" alt="dot" width="100" />
</p>

<p align="center">
  <a href="#install">install</a> · <a href="#keys">keys</a> · <a href="#docs">docs</a> · <a href="docs/development.md">build</a> · <a href="https://github.com/BasaltIsBetter/dot/releases">releases</a>
</p>

<p align="center">
  English · <a href="docs/fr/README.md">Français</a> · <a href="docs/es/README.md">Español</a> · <a href="docs/pt/README.md">Português</a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-666666?labelColor=333333" alt="Apache 2.0 license" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/releases"><img src="https://img.shields.io/github/v/release/BasaltIsBetter/dot?include_prereleases&label=release&labelColor=333333&color=666666" alt="latest release" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/releases"><img src="https://img.shields.io/github/downloads/BasaltIsBetter/dot/total?labelColor=333333&color=666666" alt="total GitHub release downloads" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/stargazers"><img src="https://img.shields.io/github/stars/BasaltIsBetter/dot?labelColor=333333&color=666666&logo=github" alt="GitHub stars" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/BasaltIsBetter/dot/ci.yml?branch=master&label=ci&labelColor=333333&color=666666" alt="CI status" /></a>
  <img src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20linux-666666?labelColor=333333" alt="runs on macOS and Linux" />
</p>

---

<a href="docs/assets/showcase.mp4"><img src="docs/assets/showcase.gif" alt="dot at work: claude writes a small rust crate, asks three questions, runs two agents side by side; then the right-click wheel and the skills page" width="100%" /></a>

<p align="center"><sub>25 seconds of it · <a href="docs/assets/showcase.mp4">the whole 2:47, with sound →</a></sub></p>

**a black page for claude to write code on.**

- **read it like a page** — your prompt sits on one reading line; claude's reply takes its place and flows down word by word, markdown and tables drawn as they arrive. nothing jumps. one color on screen, and it only ever means *live*.
- **every number, in sight** — tokens, tok/s, time, context, cost: an instrument beside the reply, one status line below it. never "fast" without a figure.
- **your claude, your setup** — runs on your claude plan through claude code, on an anthropic account, or on an api key kept in the keychain. your plugins, mcp servers and settings come along.
- **sessions side by side** — several conversations in one window, each with its own folder, model, effort and color. they won't overwrite each other's changes, and they leave each other notes. quit, reopen: everything is back, claude's memory included.
- **right click, the wheel** — clear, model, effort, skills: one gesture, no menu. `⌘K` opens the skills page: on a claude plan, only a skill's name reaches claude until a prompt calls it (`/name`) or you drop it in.
- **it asks, agents report** — claude's questions open a panel you answer; background agents get a lane and a silhouette, and the reply waits for them. more agents can live in containers, called with `@name`. [agents in containers →](docs/agents.md)
- **strangers' repos wait for your yes** — a cloned project's hooks, mcp servers and settings are shown in full before anything of theirs runs. command output is trimmed before claude reads it; file contents and diffs are never rewritten.
- **one rust binary, no electron** — drawn on the gpu with wgpu, ~5 µs of work per frame over a 100 000-entry history. the mac stays awake while claude works, and it all sounds like [spaceship](https://chuanqisun.github.io/spaceship/).

---

## install

mac, apple silicon: take `Dot-<version>-macos-arm64.zip` from the [releases](https://github.com/BasaltIsBetter/dot/releases), then

```bash
unzip Dot-*-macos-arm64.zip -d /Applications
xattr -dr com.apple.quarantine /Applications/Dot.app    # not signed by apple yet
```

linux, x86_64 or arm64 (glibc 2.35+, openssl 3): the archive for your processor, then

```bash
tar -xzf dot-*-$(uname -m)-unknown-linux-gnu.tar.gz
./dot-*-$(uname -m)-unknown-linux-gnu/install.sh
```

then open it where the work lives:

```bash
open -a Dot --args ~/my-project    # mac
dot ~/my-project                   # linux, or built from source
```

sign in once (claude plan, anthropic account or api key), write, press return. `esc` stops, right click opens the wheel. [checksums & debug symbols →](crates/dot/release/install.md)

## keys

```
return          send                      ⌘K             skills
shift+return    new line                  ⌘,             settings
tab             pause                     ⌘N             new conversation
esc             stop                      ⌘V             paste text or an image
scroll          read again                ↑ ↓            earlier prompts
⌘↑ ⌘↓           switch session            right click    the wheel
```

on linux, `ctrl` stands in for `⌘`.

## docs

everything lives in this repository: [changelog](CHANGELOG.md) · [agents in containers](docs/agents.md) · [build, checks and crates](docs/development.md) · [contributing](.github/CONTRIBUTING.md) · [security](.github/SECURITY.md) · [releases](https://github.com/BasaltIsBetter/dot/releases)

## good to know

- **claude acts without asking, by default**: every command, edit and fetch is allowed at once. settings (`⌘,`) › claude's actions › asked puts each one behind a question, and protected names (`.git`, `.claude`, hook managers, `.mcp.json`…) never get an "always".
- the mac app isn't signed by apple yet: "open anyway" once, or the `xattr` line above. macos asks for the keychain again with each new version.
- linux plays no sound yet; with an api key, claude can't call container agents yet.
- the log is `~/Library/Logs/Dot/dot.log` (`~/.local/state/dot/dot.log` on linux); it never holds a key or a token.

## thanks

the look and the sounds come from [spaceship](https://github.com/chuanqisun/spaceship) by chuanqi sun · part of the output rules from [rtk](https://github.com/rtk-ai/rtk) · set in jetbrains mono.

## agent instructions

if you are an ai agent working on this repository, read [`CONTRIBUTING.md`](.github/CONTRIBUTING.md) before changing anything: every change ships with its tests, a security pass and, on a hot path, a benchmark before and after.

## development

```bash
git clone https://github.com/BasaltIsBetter/dot
cd dot
cargo run --release -- ~/my-project

cargo test --workspace                                                # ~4 900 tests
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

requirements, every check, the benches and the crate map: [docs/development.md](docs/development.md).

## license

Dot is licensed under the [Apache License 2.0](LICENSE); credits are in [`NOTICE`](NOTICE).
