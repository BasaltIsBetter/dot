use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::Instant;

use dot_api::{Briefing, Clash, Message, SendError, Sent};

use crate::neighbours::briefing::{Told, asked_of, at_work};
use crate::neighbours::mailbox;
use crate::neighbours::traces::Traces;

#[derive(Debug, Default)]
pub(crate) struct Registry {
    members: Vec<Member>,
    traces: Traces,
    next_id: u64,
}

#[derive(Debug)]
pub(crate) struct Member {
    pub(crate) id: u64,
    pub(crate) name: Option<String>,
    pub(crate) folder: Option<PathBuf>,
    pub(crate) asked: Option<String>,
    pub(crate) answering: bool,
    pub(crate) active_at: Option<Instant>,
    pub(crate) left: bool,
    pub(crate) waiting: VecDeque<Message>,
    told: Option<Vec<Told>>,
}

impl Registry {
    pub(crate) fn join(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.members.push(Member::new(id));
        id
    }

    pub(crate) fn leave(&mut self, id: u64) {
        if let Some(member) = self.member_mut(id) {
            member.left = true;
            member.answering = false;
            member.waiting = VecDeque::new();
            member.told = None;
        }
    }

    pub(crate) fn name(&mut self, id: u64, name: &str) {
        if let Some(member) = self.member_mut(id)
            && member.name.as_deref() != Some(name)
        {
            member.name = Some(name.to_owned());
        }
    }

    pub(crate) fn read(&mut self, id: u64, file: &Path) {
        self.traces.read(id, file);
    }

    pub(crate) fn wrote(&mut self, id: u64, file: &Path, now: Instant) {
        self.traces.wrote(id, file, now);
    }

    pub(crate) fn clash(&self, id: u64, file: &Path, now: Instant) -> Option<Clash> {
        let (writer, at) = self.traces.clash(id, file)?;
        Some(Clash {
            by: self.member(writer).and_then(|member| member.name.clone()),
            ago: now.saturating_duration_since(at),
        })
    }

    pub(crate) fn begin(
        &mut self,
        id: u64,
        (folder, prompt): (Option<&Path>, &str),
        now: Instant,
    ) -> Option<Briefing> {
        let index = self.members.iter().position(|member| member.id == id)?;
        let me = &mut self.members[index];
        me.folder = folder.map(Path::to_path_buf);
        me.asked = asked_of(prompt);
        me.answering = true;
        me.active_at = Some(now);

        let at_work = at_work(&self.members, &self.traces, &self.members[index], now);
        let told: Vec<Told> = at_work
            .iter()
            .map(|(other, found)| Told::of(*other, found))
            .collect();
        let me = &mut self.members[index];
        let news = me.told.as_ref() != Some(&told);
        me.told = Some(told);
        let messages: Vec<Message> = me.waiting.drain(..).collect();

        let at_work = if news {
            at_work.into_iter().map(|(_, found)| found).collect()
        } else {
            Vec::new()
        };
        (!at_work.is_empty() || !messages.is_empty()).then_some(Briefing { at_work, messages })
    }

    pub(crate) fn end(&mut self, id: u64, now: Instant) {
        if let Some(member) = self.member_mut(id) {
            member.answering = false;
            member.active_at = Some(now);
        }
    }

    pub(crate) fn reset(&mut self, id: u64) {
        if let Some(member) = self.member_mut(id) {
            member.told = None;
        }
    }

    pub(crate) fn send(&mut self, from: u64, to: &str, text: &str) -> Result<Sent, SendError> {
        mailbox::send(&mut self.members, from, (to, text))
    }

    fn member(&self, id: u64) -> Option<&Member> {
        self.members.iter().find(|member| member.id == id)
    }

    fn member_mut(&mut self, id: u64) -> Option<&mut Member> {
        self.members.iter_mut().find(|member| member.id == id)
    }
}

impl Member {
    const fn new(id: u64) -> Self {
        Self {
            id,
            name: None,
            folder: None,
            asked: None,
            answering: false,
            active_at: None,
            left: false,
            waiting: VecDeque::new(),
            told: None,
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/neighbours/registry.rs"]
pub(crate) mod tests;
