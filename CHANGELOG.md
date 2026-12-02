# Dot changelog

One section per version, the newest at the top, titled `## [x.y.z] - YYYY-MM-DD`, then `### New`
and `### Fixed`. Written for the people who use Dot: what changes for them, not how it is done.
Pushing the tag `vx.y.z` publishes the version with this section as its notes; the release stops if
the section is missing or empty.

## [Unreleased]

### New

- Claude's replies and thinking show their Markdown: **bold**, *italic* and ~~struck~~ words,
  `code` on a quiet ground, `#` headings in bold, ``` blocks in the inks of their language without
  their fences, and links with their address receding. Tables still show as Claude writes them.
- While Claude works in a session, the Mac no longer falls asleep on its own, however long you
  stay away; the screen still turns off. It may sleep again while a question waits for your answer.
- With a Claude plan, Claude sees your skills and agents only once you name them: `/name` for a
  skill, `@name` for an agent of Claude Code or of a container, for the rest of the conversation.
  The others no longer weigh on every request: about 15,000 tokens on a setup with 108 skills and
  49 agents.
  The Skills and Agents settings bring back Claude Code's way: all of them, always.

### Fixed

- With actions asked, no line of a command can hide any more: a command taller than the window is
  shown a page at a time (↑ ↓) with the count of lines out of view, and Return allows it only once
  every line has been on screen. A command over several lines is never allowed "always", its
  summary line shows each of its lines (`⏎`), and more invisible characters (blank braille, Hangul
  fillers, variation selectors, stacked accents) show as `�`.
- Kept sessions, prompts and settings are no longer lost to a file Dot cannot read: the file is
  set aside, and only the sessions you closed are forgotten. Quitting waits for what is being
  saved, and a save that failed is tried again.
- The editor never writes over a file that changed on the disk since you opened it.
- Claude's memory of a long conversation grows by what each reply adds instead of being written
  whole again; a restored session is drawn again only when you first open it.
- Text fades and streams without being laid out again at each frame (a frame of a fade: 1.2 ms →
  37 µs).
- With actions asked, Claude cannot reach the web through an API key or an account unless the
  conversation already did; a tool Dot does not know is asked with what it would do, and "always"
  covers only that.
- A hidden window finishes its replies and sends the prompt waiting after them; so does Escape
  while a reply ends. The status bar and the first card follow the session you look at.
- Outputs cut for Claude no longer name wrong line numbers, count what carriage returns drew over,
  and cut very long lines and outputs that are not text.
- Agents in containers that may write cannot change `.git`, `.claude`, `.cargo`, `.vscode` or
  `.envrc`, sign in once per project, and stop when idle.
- The installers refuse to replace a Dot that runs or another app named Dot. On Linux, Dot needs
  OpenSSL 3 (`libssl.so.3`) and no longer waits forever for a locked keyring.
- macOS asks with a reason, in your language, before Claude's commands control another app or open
  your Desktop, Documents or Downloads folders.
- Agents that Claude starts in the background finish their work: Dot no longer stops them when
  Claude's turn ends, shows them working with the time they really take, and shows what Claude says
  of their reports in the same reply.
