mod questions;

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use dot_api::{
    Action, Answers, Cancellation, Decision, Permission, PermissionMode, Permissions, Policy,
    Questions, Verdict,
};

use crate::reply::awake::{Vigil, Wakefulness};
use crate::reply::{News, ReplyNews};

const CANCELLATION_CHECK: Duration = Duration::from_millis(50);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Allow,
    Always,
    Deny,
}

#[derive(Clone, Debug)]
pub(crate) struct Asking {
    shared: Arc<Mutex<Shared>>,
    trusted: Trusted,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Trusted(Arc<Mutex<Vec<String>>>);

#[derive(Debug)]
struct Shared {
    waiting: Option<Sender<Decision>>,
    questioned: Option<Sender<Answers>>,
    policy: Policy,
}

pub(crate) struct Asker<'d, W: Wakefulness> {
    pub(crate) id: u64,
    pub(crate) asking: Asking,
    pub(crate) deliver: &'d dyn Fn(ReplyNews),
    pub(crate) vigil: &'d Vigil<'d, W>,
}

impl Asking {
    pub(crate) fn new(mode: PermissionMode) -> Self {
        Self {
            shared: Arc::new(Mutex::new(Shared {
                waiting: None,
                questioned: None,
                policy: Policy::new(mode),
            })),
            trusted: Trusted::default(),
        }
    }

    pub(crate) fn trusting(mut self, trusted: Trusted) -> Self {
        self.trusted = trusted;
        self
    }

    pub(crate) fn switch_to(&self, mode: PermissionMode) {
        self.shared().policy.switch_to(mode);
    }

    pub(crate) fn answer(&self, answer: Answer, permission: &Permission) -> bool {
        let mut shared = self.shared();
        let Some(waiting) = shared.waiting.take() else {
            return false;
        };
        if answer == Answer::Always {
            shared.policy.grant_always(&permission.action);
            if let Action::TrustProject { folder, .. } = &permission.action {
                self.trusted.trust(folder);
            }
        }
        let decision = match answer {
            Answer::Allow | Answer::Always => Decision::Allow,
            Answer::Deny => Decision::Deny,
        };
        waiting.send(decision).is_ok()
    }

    fn shared(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn trusts(&self, action: &Action) -> bool {
        matches!(action, Action::TrustProject { folder, .. } if self.trusted.holds(folder))
    }
}

impl Trusted {
    pub(crate) fn trust_all(&self, folders: Vec<String>) {
        for folder in folders {
            self.trust(&folder);
        }
    }

    pub(crate) fn folders(&self) -> Vec<String> {
        self.list().clone()
    }

    fn trust(&self, folder: &str) {
        let mut folders = self.list();
        if !folders.iter().any(|trusted| trusted == folder) {
            folders.push(folder.to_owned());
        }
    }

    fn holds(&self, folder: &str) -> bool {
        self.list().iter().any(|trusted| trusted == folder)
    }

    fn list(&self) -> MutexGuard<'_, Vec<String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<W: Wakefulness> Permissions for Asker<'_, W> {
    fn ask(&self, permission: &Permission, cancellation: &Cancellation) -> Decision {
        if cancellation.is_cancelled() {
            return Decision::Deny;
        }
        if self.asking.trusts(&permission.action) {
            return Decision::Allow;
        }

        let answers = {
            let mut shared = self.asking.shared();
            if shared.policy.judge(&permission.action) == Verdict::Allow {
                return Decision::Allow;
            }
            let (sender, answers) = mpsc::channel();
            shared.waiting = Some(sender);
            answers
        };

        self.vigil.rest_while(|| {
            (self.deliver)(ReplyNews {
                id: self.id,
                news: News::Asked(permission.clone()),
            });
            waited(&answers, cancellation, Decision::Deny)
        })
    }

    fn put_questions(&self, questions: &Questions, cancellation: &Cancellation) -> Answers {
        self.wait_for_answers(questions, cancellation)
    }

    fn asks_first(&self) -> bool {
        self.asking.shared().policy.asks_first()
    }
}

fn waited<T>(answers: &Receiver<T>, cancellation: &Cancellation, otherwise: T) -> T {
    loop {
        match answers.recv_timeout(CANCELLATION_CHECK) {
            Ok(answer) => return answer,
            Err(RecvTimeoutError::Timeout) if !cancellation.is_cancelled() => {}
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => return otherwise,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/reply/asking/mod.rs"]
mod tests;
