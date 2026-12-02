use dot_api::Chat;

use crate::reply::{News, ReplyNews};
use crate::worker::Mailbox;

pub(super) const LISTED: u64 = u64::MAX;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Listed {
    pub(crate) through: u64,
    pub(crate) skills: Vec<String>,
}

#[derive(Debug, Default)]
pub(super) struct Reporter {
    through: u64,
    reported: Vec<String>,
}

impl Reporter {
    pub(super) const fn listed_through(&mut self, sequence: u64) {
        self.through = sequence;
    }

    pub(super) fn report(
        &mut self,
        chat: &impl Chat,
        mailbox: &impl Mailbox<ReplyNews>,
        always: bool,
    ) {
        let listed = chat.listed_skills();
        if !always && self.reported == listed {
            return;
        }
        self.reported.clone_from(&listed);
        mailbox.deliver(ReplyNews {
            id: LISTED,
            news: News::Listed(Listed {
                through: self.through,
                skills: listed,
            }),
        });
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/reply/listed.rs"]
mod tests;
