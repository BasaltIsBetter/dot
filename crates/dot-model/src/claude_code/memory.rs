use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::claude_code::ClaudeCodeChat;
use crate::claude_code::launch::SessionId;
use crate::claude_code::listing::Named;
use crate::claude_code::loading::InContext;
use crate::context::Ledger;

const SESSION: &str = "session";
const BILLED: &str = "billed";
const LEDGER: &str = "ledger";
const NAMED: &str = "named";
const IN_CONTEXT: &str = "in_context";

#[derive(Debug, Serialize)]
pub(crate) struct Kept<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    session: Option<&'a str>,
    billed: u64,
    ledger: &'a Ledger,
    #[serde(skip_serializing_if = "Named::is_empty")]
    named: &'a Named,
    #[serde(skip_serializing_if = "InContext::is_empty")]
    in_context: &'a InContext,
}

impl ClaudeCodeChat {
    pub(crate) fn kept(&self) -> Kept<'_> {
        Kept {
            session: self.session.as_ref().map(SessionId::as_str),
            billed: self.billed,
            ledger: &self.ledger,
            named: &self.named,
            in_context: &self.in_context,
        }
    }

    pub(crate) fn take_up(&mut self, kept: &Value) {
        self.named = kept
            .get(NAMED)
            .and_then(|named| Named::deserialize(named).ok())
            .map_or_default(Named::bounded);
        let Some(session) = kept
            .get(SESSION)
            .and_then(Value::as_str)
            .and_then(SessionId::parse)
        else {
            return;
        };
        self.session = Some(session);
        self.billed = kept.get(BILLED).and_then(Value::as_u64).unwrap_or_default();
        self.ledger = kept
            .get(LEDGER)
            .and_then(|ledger| Ledger::deserialize(ledger).ok())
            .unwrap_or(Ledger::NOTHING_YET);
        self.in_context = kept
            .get(IN_CONTEXT)
            .and_then(|in_context| InContext::deserialize(in_context).ok())
            .map_or_default(InContext::bounded);
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-model/claude_code/memory.rs"]
mod tests;
