# Dot changelog

One section per version, the newest at the top, titled `## [x.y.z] - YYYY-MM-DD`, then `### New`
and `### Fixed`. Written for the people who use Dot: what changes for them, not how it is done.
Pushing the tag `vx.y.z` publishes the version with this section as its notes; the release stops if
the section is missing or empty.

## [0.1.0] - 2026-12-04

The first version of Dot: a coding agent for macOS and Linux, in the spirit of Claude Code, built
to be faster, leaner and more thoughtful. A black window drawn on the GPU, where you write to
Claude, who answers as a stream and works in your project's folder with its tools.

Open it on a project with `dot ~/my-project`, or `open -a Dot --args ~/my-project` on a Mac.

> **Claude's actions are allowed at once by default**: it reads, writes and runs commands in the
> project's folder without asking, as Claude Code does with its permissions bypassed. To be asked
> first, set **Claude's actions** to **Asked** in the settings (cmd+,).

### New

**Writing to Claude**

- Sign in with a Claude plan (through Claude Code), an Anthropic account (through `ant`) or an
  Anthropic API key, kept in the system's keychain.
- A teleprompter: you write on a fixed reading line; Claude's reply takes the place of your
  question, then flows down word by word, in the color of what is live, and cools to white once
  it settles.
- Replies show their Markdown: bold, italic, struck words, `code`, headings, code blocks in the
  inks of their language, and links.
- An instrument beside the reply measures it as it comes: time to the first word, rate, tokens,
  cost, thinking, and the agents at work. The status bar keeps the session's model, effort,
  context and cost.
- Claude works in the project's folder: it reads, writes, searches, runs commands and reaches the
  web. A running command opens a curtain of its last lines, then folds into one line with its
  result and its time; commands that follow one another stack on that line.
- Changed files show as code blocks under the reply; hovering a changed line shows the old one,
  and a click on the file's name opens it in a small editor.
- When Claude (or one of its agents) has questions, they open in their own panel, answered with
  the keyboard.
- Agents that Claude starts get a lane and a silhouette under the reply, and the reply waits for
  the ones working in the background.
- What commands print is shortened before Claude reads it (repeated paths, file lists, progress),
  never the content of a file or a diff; the "Command outputs" settings choose how much.

**Sessions**

- Several sessions in one window, each with its own folder, color, model and effort; cmd+N starts
  a new conversation, right-click opens the wheel to clear it or change the model and the effort.
- Sessions come back at launch as you left them, Claude's memory included; ↑ and ↓ bring back the
  prompts already sent.
- The sessions of a window keep out of each other's way: Claude cannot write over a file another
  session changed since it last read it, is told what the others are doing in the project, and can
  leave them a message.
- A session in the background that waits for your answer calls for you; one that finished flashes.
- While a session works, the Mac does not fall asleep on its own; the screen still turns off.
- Opened without a project (from the Dock or the Finder), a session works in an empty folder of
  its own (`scratch`, in `~/Library/Application Support/Dot` on a Mac, `~/.local/share/dot` on
  Linux), apart from the sessions and settings Dot keeps.

**Skills, projects, containers**

- With a Claude plan, Claude sees your skills only once you name them (`/name`); about 15,000
  tokens saved at every request on a setup with a hundred skills. The skills page (cmd+K) maps the
  context and loads skills for the conversation, by families, with favorites.
- A project's own Claude Code settings, hooks and MCP servers wait for your agreement, once per
  folder, with every command they would run shown in full: cloning a repository never runs its
  code on its own. When Dot cannot read one of these files whole, Claude Code starts with your own
  settings only.
- Agents can live in Docker or Podman containers (`dot-agents`) and be called by Claude with
  `@name`.

**Settings, sounds, languages**

- Settings open with cmd+, and apply at once: model, effort, summaries, Claude's actions, color,
  size, column width, reading line, caret, sessions column, status bar, sounds.
- The sounds of Spaceship on Dot's gestures, with their volume (Mac).
- English, French, Spanish and Brazilian Portuguese, following the system's languages.

### Before you start

- These builds are not signed by Apple yet: macOS refuses to open the app the first time (see
  "Install" below).
- On Linux, Dot is silent for now.
- With an API key, Claude cannot call the agents in containers yet.
