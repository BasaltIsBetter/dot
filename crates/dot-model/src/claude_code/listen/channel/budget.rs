use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

pub(crate) const MOST_QUEUED_BYTES: usize = 32 * 1_024 * 1_024;
const ROOM_AWAITED: Duration = Duration::from_millis(1);

#[derive(Debug)]
pub(crate) struct Kept {
    bytes: Vec<u8>,
    budget: Option<(Arc<Budget>, usize)>,
}

#[derive(Debug, Default)]
pub(crate) struct Budget {
    spent: AtomicUsize,
    closed: AtomicBool,
}

impl Budget {
    pub(crate) fn wait_for(&self, bytes: usize) -> bool {
        loop {
            if self.closed.load(Ordering::Acquire) {
                return false;
            }
            if self.take(bytes) {
                return true;
            }
            thread::sleep(ROOM_AWAITED);
        }
    }

    pub(crate) fn take(&self, bytes: usize) -> bool {
        self.spent
            .try_update(Ordering::AcqRel, Ordering::Acquire, |spent| {
                let fits = spent == 0 || spent.saturating_add(bytes) <= MOST_QUEUED_BYTES;
                fits.then(|| spent.saturating_add(bytes))
            })
            .is_ok()
    }

    fn give_back(&self, bytes: usize) {
        let mut spent = self.spent.load(Ordering::Acquire);
        while let Err(now) = self.spent.compare_exchange_weak(
            spent,
            spent.saturating_sub(bytes),
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            spent = now;
        }
    }

    pub(crate) fn close(&self) {
        self.closed.store(true, Ordering::Release);
    }
}

impl Kept {
    pub(crate) fn new(bytes: Vec<u8>) -> Self {
        Self {
            bytes,
            budget: None,
        }
    }

    pub(crate) fn within(bytes: Vec<u8>, budget: &Arc<Budget>, held: usize) -> Self {
        Self {
            bytes,
            budget: Some((Arc::clone(budget), held)),
        }
    }

    pub(crate) fn into_bytes(mut self) -> Vec<u8> {
        std::mem::take(&mut self.bytes)
    }
}

impl Deref for Kept {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.bytes
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        if let Some((budget, held)) = &self.budget {
            budget.give_back(*held);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-model/claude_code/listen/channel/budget.rs"]
mod tests;
