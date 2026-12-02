use dot_api::{Chat, LoadedSkill};

use crate::reply::{News, ReplyNews};
use crate::worker::Mailbox;

pub(super) const LOADED: u64 = u64::MAX;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Loaded {
    pub(crate) through: u64,
    pub(crate) skills: Vec<LoadedSkill>,
}

#[derive(Debug, Default)]
pub(super) struct Reporter {
    through: u64,
    reported: Vec<LoadedSkill>,
}

impl Reporter {
    pub(super) const fn loaded_through(&mut self, sequence: u64) {
        self.through = sequence;
    }

    pub(super) fn report(
        &mut self,
        chat: &impl Chat,
        mailbox: &impl Mailbox<ReplyNews>,
        always: bool,
    ) {
        let loaded = chat.loaded_skills();
        if !always && self.reported == loaded {
            return;
        }
        self.reported.clone_from(&loaded);
        mailbox.deliver(ReplyNews {
            id: LOADED,
            news: News::Loaded(Loaded {
                through: self.through,
                skills: loaded,
            }),
        });
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/reply/loaded.rs"]
mod tests;
