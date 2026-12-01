use std::time::{Duration, Instant};

const TIME_TO_READ_A_REPORT: Duration = Duration::from_secs(5);

#[derive(Debug, Default)]
pub(crate) struct Waiting {
    working: Vec<Task>,
    idle_since: Option<Instant>,
    unread_since: Option<Instant>,
}

#[derive(Debug)]
struct Task {
    id: String,
    tool: String,
}

impl Waiting {
    pub(crate) fn started(&mut self, task: String, tool: String) {
        self.working.push(Task { id: task, tool });
    }

    pub(crate) fn ended(&mut self, task: &str) -> bool {
        let Some(at) = self.working.iter().position(|working| working.id == task) else {
            return false;
        };
        self.working.swap_remove(at);
        true
    }

    pub(crate) fn call_ended(&mut self, tool: &str) {
        self.working.retain(|working| working.tool != tool);
    }

    pub(crate) const fn reported(&mut self, now: Instant) {
        self.unread_since = Some(now);
    }

    pub(crate) const fn requested(&mut self) {
        self.idle_since = None;
        self.unread_since = None;
    }

    pub(crate) const fn idle(&mut self, now: Instant) {
        self.idle_since = Some(now);
    }

    pub(crate) fn keeps_listening(&self, now: Instant) -> bool {
        let Some(idle_since) = self.idle_since else {
            return true;
        };
        if !self.working.is_empty() {
            return true;
        }
        self.unread_since.is_some_and(|reported| {
            now.saturating_duration_since(idle_since.max(reported)) < TIME_TO_READ_A_REPORT
        })
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-model/claude_code/listen/agents/waiting.rs"]
mod tests;
