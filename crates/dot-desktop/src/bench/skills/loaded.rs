use std::time::Instant;

use dot_api::{Detail, ReplyEvent, ToolEnd, ToolKind, ToolUse};

use crate::bench::IdTranslator;
use crate::bench::conversation::{
    ConversationBench, RETINA, SETTLED, TOKENS_OF_A_REPLY, WINDOW, say, send,
};
use crate::canvas::Layout;
use crate::conversation::Conversation;

const LOADED_BY_A_REPLY: &str = "skill";
const WAITING: &str = "waiting";

impl ConversationBench {
    /// Builds a conversation of `exchanges` short prompts, each answered after loading a skill
    /// of its own, with the last `loaded` of those skills loaded and in Claude's context, and
    /// `loaded` more waiting to be loaded; the view at the end and every animation over.
    #[must_use]
    pub fn with_skills_loaded(exchanges: usize, loaded: usize) -> Self {
        let layout = Layout::reflowed(WINDOW, RETINA);
        let start = Instant::now();
        let mut conversation = Conversation::default();
        for exchange in 0..exchanges {
            send(&mut conversation, &format!("question {exchange}"), start);
            load(&mut conversation, exchange, start);
            say(&mut conversation, &format!("answer {exchange}"), start);
            conversation.end_reply(None, Some(TOKENS_OF_A_REPLY), start);
        }
        let in_context = (exchanges.saturating_sub(loaded)..exchanges)
            .map(|exchange| format!("{LOADED_BY_A_REPLY}-{exchange}"));
        let waiting = (0..loaded).map(|index| format!("{WAITING}-{index}"));
        let names: Vec<String> = in_context.chain(waiting).collect();
        conversation.see_loaded(&names, |name| name.starts_with(LOADED_BY_A_REPLY));
        Self {
            conversation,
            layout,
            now: start + SETTLED,
        }
    }
}

fn load(conversation: &mut Conversation, exchange: usize, now: Instant) {
    let id = format!("loading-{exchange}");
    let started = ReplyEvent::ToolStarted {
        id: id.clone(),
        tool: ToolUse {
            kind: ToolKind::Skill,
            subject: format!("{LOADED_BY_A_REPLY}-{exchange}"),
        },
    };
    let ended = ReplyEvent::ToolEnded {
        id,
        end: ToolEnd::Done(Detail::Nothing),
    };
    conversation.hear(started, now, &IdTranslator);
    conversation.hear(ended, now, &IdTranslator);
}
