use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::messages::{MessagesChat, SERVER_TOOL_USE, holds};

const SEPARATOR: u8 = b',';

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeptMessage {
    role: Role,
    #[serde(rename = "content")]
    _content: IgnoredAny,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    User,
    Assistant,
}

impl MessagesChat {
    pub(crate) fn history(&self) -> &[u8] {
        &self.history
    }

    pub(crate) const fn round(&self) -> u64 {
        self.round
    }

    pub(crate) fn take_up(&mut self, history: Vec<u8>) {
        self.round = self.round.wrapping_add(1);
        if is_a_conversation(&history) {
            self.reached_the_web = holds(&history, SERVER_TOOL_USE);
            self.history = history;
        }
    }
}

fn is_a_conversation(history: &[u8]) -> bool {
    let mut rest = history;
    let mut first = true;
    loop {
        let mut messages = serde_json::Deserializer::from_slice(rest).into_iter::<KeptMessage>();
        let Some(Ok(message)) = messages.next() else {
            return false;
        };
        if first && message.role != Role::User {
            return false;
        }
        first = false;
        let after = rest
            .get(messages.byte_offset()..)
            .unwrap_or_default()
            .trim_ascii_start();
        match after.split_first() {
            None => return true,
            Some((&SEPARATOR, next)) => rest = next,
            Some(_) => return false,
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-model/messages/memory.rs"]
mod tests;
