//! Agents that live in containers and answer when they are called.
//!
//! Each agent is described by one JSON file of the user's, an [`AgentSpec`] of the [`Roster`]:
//! its image, what it may touch of the project, its limits, its instructions. The [`Fleet`] gives
//! it a container of its own for each project, and a home of its own for each project and user:
//! its sign-in, its conversations and its settings are seen from no other project. The first
//! call creates the container, the next ones wake it; it sleeps a minute after the last call
//! made in it, and everything left running inside ends with it. [`Fleet::call`] hands a prompt to
//! the agent and returns its answer, with what it does meanwhile; a call that ends, or is stopped,
//! ends what it started in the background too.
//!
//! The [`Engine`] is the user's own Docker or Podman, through its command line. A container has
//! no capability, gains no privilege, runs as the user, cannot change its image, and sees of this
//! machine only the project's folder, read-only unless the agent's file says otherwise; even
//! then, what the project holds of what runs later on this machine (`.git`, `.claude`, `.cargo`,
//! `.vscode`, `.envrc`, git hook managers, `.mcp.json`, mise) stays read-only. Agents are never read from a project: opening one must
//! not decide which images run or what they may see.
//!
//! [`serve`] offers the same calls to Claude over the Model Context Protocol; the `dot-agents`
//! program offers them to the user in a terminal.

mod engine;
mod fleet;
mod mcp;
mod roster;
mod spec;

pub use crate::engine::{Engine, EngineError, EngineKind, locate_engine};
pub use crate::fleet::{Answer, Call, CallError, CallEvent, Fleet, Listed, Project, ProjectError};
pub use crate::mcp::serve;
pub use crate::roster::{Roster, RosterError, agents_folder, has_agents};
pub use crate::spec::{Access, AgentName, AgentSpec, Network, SpecError};

#[cfg(test)]
#[path = "../../../tests/memory_ceiling.rs"]
mod memory_ceiling;
