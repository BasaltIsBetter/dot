mod asking;
mod awake;
mod loaded;
mod recorder;
mod runner;

use std::sync::Arc;
use std::thread::JoinHandle;

use dot_api::{
    Answers, Cancellation, Chat, Connector, Journal, Permission, PermissionMode, Prompt, Questions,
    Reply, ReplyEvent, Session, Tuning,
};

use crate::error::Problem;
use crate::skills::Change;
use crate::worker::Mailbox;

use self::asking::Asking;
pub(crate) use self::asking::{Answer, Trusted};
#[cfg(test)]
pub(crate) use self::awake::tests::RecordingWakefulness;
pub(crate) use self::awake::{SystemWakefulness, Wakefulness};
pub(crate) use self::loaded::Loaded;
pub(crate) use self::recorder::{Clock, Opened, Recorder};
use self::runner::{Crew, Job, Runner};

pub(crate) struct Replies<K, S, H, M, J, W> {
    connector: Arc<K>,
    session: Arc<S>,
    wakefulness: Arc<W>,
    mailbox: M,
    chat: Option<(H, Recorder<J>)>,
    runner: Option<Runner>,
    live: Option<Live>,
    settling: Option<Cancellation>,
    asking: Asking,
    asked: Option<Permission>,
    questioned: bool,
    next_id: u64,
}

#[derive(Debug)]
pub(crate) struct ReplyNews {
    id: u64,
    news: News,
}

impl ReplyNews {
    pub(crate) const fn is_a_piece(&self) -> bool {
        matches!(self.news, News::Piece(_))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum News {
    Piece(ReplyEvent),
    Asked(Permission),
    Questioned(Questions),
    Ended(Result<Reply, Problem>),
    Loaded(Loaded),
}

struct Live {
    id: u64,
    cancellation: Cancellation,
}

impl<K, S, H, M, J, W> Replies<K, S, H, M, J, W>
where
    K: Connector + 'static,
    S: Session + 'static,
    H: Chat + 'static,
    M: Mailbox<ReplyNews>,
    J: Journal + 'static,
    W: Wakefulness,
{
    pub(crate) fn new(
        (connector, wakefulness): (Arc<K>, Arc<W>),
        session: Arc<S>,
        chat: (H, Recorder<J>),
        mode: PermissionMode,
        mailbox: M,
    ) -> Self {
        Self {
            connector,
            session,
            wakefulness,
            mailbox,
            chat: Some(chat),
            runner: None,
            live: None,
            settling: None,
            asking: Asking::new(mode),
            asked: None,
            questioned: false,
            next_id: 0,
        }
    }

    pub(crate) fn ask(&mut self, prompt: Prompt, opened: Opened) {
        let id = self.next_id;
        self.next_id += 1;
        let cancellation = Cancellation::new();
        let settling = self.settling.get_or_insert_with(Cancellation::new).clone();
        let Some(runner) = self.runner() else {
            return;
        };
        runner.send(Job::Reply {
            id,
            prompt,
            opened,
            cancellation: cancellation.clone(),
            settling,
        });
        self.live = Some(Live { id, cancellation });
    }

    pub(crate) fn tune(&mut self, tuning: Tuning) {
        if let Some((chat, _)) = self.chat.as_mut() {
            chat.tune(tuning);
            return;
        }
        if let Some(runner) = self.runner.as_ref() {
            runner.send(Job::Tune(tuning));
        }
    }

    pub(crate) fn switch_to(&self, mode: PermissionMode) {
        self.asking.switch_to(mode);
    }

    pub(crate) fn start_over(&mut self) {
        self.stop_settling();
        if let Some(runner) = self.runner() {
            runner.send(Job::Reset);
        }
    }

    pub(crate) fn clear(&mut self) {
        self.stop_settling();
        if let Some(runner) = self.runner() {
            runner.send(Job::Clear);
        }
    }

    pub(crate) fn stop(&mut self) -> bool {
        self.asked = None;
        self.questioned = false;
        let Some(live) = self.live.take() else {
            return false;
        };
        live.cancellation.cancel();
        self.stop_settling();
        true
    }

    pub(crate) fn hear(&mut self, news: ReplyNews) -> Option<News> {
        if let News::Loaded(_) = news.news {
            return Some(news.news);
        }
        if self.live.as_ref()?.id != news.id {
            return None;
        }
        match &news.news {
            News::Asked(permission) => self.asked = Some(permission.clone()),
            News::Questioned(_) => self.questioned = true,
            News::Ended(_) => {
                self.live = None;
                self.asked = None;
                self.questioned = false;
            }
            News::Piece(_) | News::Loaded(_) => {}
        }
        Some(news.news)
    }

    pub(crate) fn load_skill(&mut self, change: Change) {
        if let Some(runner) = self.runner() {
            runner.send(Job::Load(change));
        }
    }

    pub(crate) fn report_skills(&mut self) {
        if let Some(runner) = self.runner() {
            runner.send(Job::Report);
        }
    }

    pub(crate) fn trusting(mut self, trusted: Trusted) -> Self {
        self.asking = self.asking.clone().trusting(trusted);
        self
    }

    pub(crate) const fn asked(&self) -> Option<&Permission> {
        self.asked.as_ref()
    }

    pub(crate) fn answer(&mut self, answer: Answer) -> bool {
        self.asked
            .take()
            .is_some_and(|permission| self.asking.answer(answer, &permission))
    }

    pub(crate) fn answer_questions(&mut self, answers: Answers) -> bool {
        std::mem::take(&mut self.questioned) && self.asking.answer_questions(answers)
    }

    pub(crate) fn stop_all(&mut self) -> Option<JoinHandle<()>> {
        self.stop();
        self.stop_settling();
        self.chat = None;
        self.runner.take().and_then(|mut runner| runner.let_go())
    }

    fn runner(&mut self) -> Option<&Runner> {
        if let Some(chat) = self.chat.take() {
            let crew = Crew {
                connector: Arc::clone(&self.connector),
                session: Arc::clone(&self.session),
                wakefulness: Arc::clone(&self.wakefulness),
                asking: self.asking.clone(),
                mailbox: self.mailbox.clone(),
            };
            self.runner = Some(Runner::start(chat, crew));
        }
        self.runner.as_ref()
    }
}

impl<K, S, H, M, J, W> Replies<K, S, H, M, J, W> {
    fn stop_settling(&mut self) {
        if let Some(settling) = self.settling.take() {
            settling.cancel();
        }
    }
}

impl<K, S, H, M, J, W> Drop for Replies<K, S, H, M, J, W> {
    fn drop(&mut self) {
        if let Some(live) = self.live.take() {
            live.cancellation.cancel();
        }
        self.stop_settling();
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/reply/mod.rs"]
pub(crate) mod tests;
