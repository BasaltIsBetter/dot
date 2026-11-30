use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use dot_api::{Archive, ArchiveError, Arrangement, KeptId, PromptHistory, Shelf};

use crate::worker::{Mailbox, Workers};

pub(crate) const RETRY: Duration = Duration::from_secs(5);

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum KeptNews {
    Restored(Shelf),
    Unrestored,
    Prompts(Vec<String>),
    Arranged(Outcome),
    Saved(Outcome),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Outcome {
    generation: u64,
    kept: bool,
}

pub(crate) struct Keeping<A, R, M> {
    archive: Arc<A>,
    prompts: Arc<R>,
    workers: Workers<M>,
    arranged: Written,
    saved: Written,
    restored: bool,
    loaded: bool,
    last: Option<Arrangement>,
    prompts_kept: Option<u64>,
    retry_at: Option<Instant>,
}

#[derive(Default)]
struct Written {
    done: Arc<Mutex<u64>>,
    asked: u64,
}

impl<A, R, M> Keeping<A, R, M>
where
    A: Archive + 'static,
    R: PromptHistory + 'static,
    M: Mailbox<KeptNews>,
{
    pub(crate) fn new(archive: Arc<A>, prompts: R, mailbox: M) -> Self {
        Self {
            archive,
            prompts: Arc::new(prompts),
            workers: Workers::new(mailbox),
            arranged: Written::default(),
            saved: Written::default(),
            restored: false,
            loaded: false,
            last: None,
            prompts_kept: None,
            retry_at: None,
        }
    }

    pub(crate) fn start(&mut self, alive: Vec<KeptId>) {
        let archive = Arc::clone(&self.archive);
        self.workers.spawn(
            move |_| KeptNews::Restored(archive.restore(&alive)),
            || Some(KeptNews::Unrestored),
        );
        let prompts = Arc::clone(&self.prompts);
        self.workers
            .spawn(move |_| KeptNews::Prompts(prompts.load()), || None);
    }

    pub(crate) const fn has_restored(&self) -> bool {
        self.restored
    }

    pub(crate) const fn restored(&mut self) {
        self.restored = true;
    }

    pub(crate) const fn loaded(&mut self) {
        self.loaded = true;
    }

    pub(crate) fn last_arrangement(&self) -> Option<&Arrangement> {
        self.last.as_ref()
    }

    pub(crate) fn may_write(&self, now: Instant) -> bool {
        self.retry_at.is_none_or(|retry_at| now >= retry_at)
    }

    pub(crate) const fn write_at_once(&mut self) {
        self.retry_at = None;
    }

    pub(crate) fn arrange(&mut self, arrangement: Arrangement) {
        if !self.restored {
            return;
        }
        self.last = Some(arrangement.clone());
        let generation = self.arranged.next();
        let archive = Arc::clone(&self.archive);
        let done = Arc::clone(&self.arranged.done);
        self.workers.spawn(
            move |_| {
                let kept = unless_outdated(&done, generation, || archive.arrange(&arrangement));
                KeptNews::Arranged(Outcome { generation, kept })
            },
            move || {
                Some(KeptNews::Arranged(Outcome {
                    generation,
                    kept: false,
                }))
            },
        );
    }

    pub(crate) fn keep_prompts(&mut self, prompts: &[String], changes: u64) {
        if !self.loaded || self.prompts_kept == Some(changes) {
            return;
        }
        self.prompts_kept = Some(changes);
        let generation = self.saved.next();
        let history = Arc::clone(&self.prompts);
        let done = Arc::clone(&self.saved.done);
        let prompts = prompts.to_vec();
        self.workers.spawn(
            move |_| {
                let kept = unless_outdated(&done, generation, || history.save(&prompts));
                KeptNews::Saved(Outcome { generation, kept })
            },
            move || {
                Some(KeptNews::Saved(Outcome {
                    generation,
                    kept: false,
                }))
            },
        );
    }

    pub(crate) fn arranged(&mut self, outcome: Outcome, now: Instant) {
        if !outcome.kept && outcome.generation == self.arranged.asked {
            self.last = None;
            self.retry_at = Some(now + RETRY);
        }
    }

    pub(crate) fn saved(&mut self, outcome: Outcome, now: Instant) {
        if !outcome.kept && outcome.generation == self.saved.asked {
            self.prompts_kept = None;
            self.retry_at = Some(now + RETRY);
        }
    }

    pub(crate) fn finish(&mut self) {
        self.workers.stop_all();
    }
}

impl Written {
    const fn next(&mut self) -> u64 {
        self.asked += 1;
        self.asked
    }
}

fn unless_outdated(
    done: &Mutex<u64>,
    generation: u64,
    write: impl FnOnce() -> Result<(), ArchiveError>,
) -> bool {
    let mut last = done.lock().unwrap_or_else(PoisonError::into_inner);
    if *last > generation {
        return true;
    }
    *last = generation;
    write().map_or_else(
        |error| {
            tracing::warn!(%error, "the sessions or the prompts were not kept");
            false
        },
        |()| true,
    )
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/keeping/mod.rs"]
pub(crate) mod tests;
