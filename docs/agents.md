# Agents in containers

**English** · [Français](fr/agents.md) · [Español](es/agents.md) · [Português](pt/agents.md)

Agents can live in Docker (or Podman) containers and be called on demand, from a terminal or by
Claude in Dot (`@reviewer look at this file`): each agent has a container and a home of its own
per project, woken by a call and asleep again a minute after the last one.

```bash
cargo build --release -p dot-container           # the command: target/release/dot-agents
dot-agents new reviewer                          # describes an agent, to edit afterwards
dot-agents build                                 # builds the image, with Claude Code inside
dot-agents --folder ~/my-project login reviewer  # connects the agent to Claude, once per project
dot-agents --folder ~/my-project call reviewer "Review the last commit"
dot-agents list                                  # the agents and their containers
dot-agents --folder ~/my-project stop reviewer   # puts the agent to sleep
```

Agents are described in JSON in `~/.config/dot/agents/` (`~/Library/Application
Support/Dot/agents/` on Mac), never in a project: opening an unknown repository starts none.

| Field | Role | Default |
|---|---|---|
| `description` | what Claude reads to pick the agent | empty |
| `workspace` | access to the project's folder: `none`, `read`, `write` | `read` |
| `network` | `bridge`, or `none` for an agent without network (which therefore cannot be Claude) | `bridge` |
| `memory`, `cpus`, `processes` | the container's limits | `2g`, 2, 512 |
| `minutes` | the longest a call may last | 30 |
| `model`, `instructions` | model and instructions of Claude Code in the container | none |
| `command` | program that answers instead of Claude Code (request on its input, answer on its output) | Claude Code |
| `image` | the container's image; it must provide `sh`, `tr`, `grep`, `sleep` and a `/home/agent` everyone can write to; nothing else of it can be written | `dot-agent:latest` |
| `env` | names of the variables passed on to the agent | none |

The container has no privilege (`--cap-drop ALL`, `no-new-privileges`), runs as the user and sees
only the project, at the same path as on the machine; the whole home folder, the root of the disk
and a folder holding the agents' descriptions are refused. Inside, Claude Code asks for no
permission: the container bounds the agent. An agent in `write` can change the project, but `.git`,
`.claude`, `.cargo`, `.vscode`, `.envrc`, `.husky`, `.mcp.json` and the like at its top stay read-only when they exist (so it cannot
commit); it can still create them when missing, and change the project's code, which runs later on
the machine. Claude can call the agents in Dot when `dot-agents` sits beside `dot` and the
connection goes through Claude Code; not yet with an API key. Unless the Agents setting says
always, Claude is told of them from the first prompt that names one.
