# Dot changelog

One section per version, the newest at the top, titled `## [x.y.z] - YYYY-MM-DD`, then `### New`
and `### Fixed`. Written for the people who use Dot: what changes for them, not how it is done.
Pushing the tag `vx.y.z` publishes the version with this section as its notes; the release stops if
the section is missing or empty.

## [Unreleased]

### New

- While Claude works in a session, the Mac no longer falls asleep on its own, however long you
  stay away; the screen still turns off. It may sleep again while a question waits for your answer.
- With a Claude plan, Claude sees your skills and agents only once you name them: `/name` for a
  skill, `@name` for an agent of Claude Code or of a container, for the rest of the conversation.
  The others no longer weigh on every request: about 15,000 tokens on a setup with 108 skills and
  49 agents.
  The Skills and Agents settings bring back Claude Code's way: all of them, always.
