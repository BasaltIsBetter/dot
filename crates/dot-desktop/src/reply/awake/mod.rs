#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

use std::cell::Cell;

#[cfg(target_os = "linux")]
pub(crate) use self::linux::SystemWakefulness;
#[cfg(target_os = "macos")]
pub(crate) use self::macos::SystemWakefulness;

pub(crate) trait Wakefulness: Send + Sync + 'static {
    type Hold;

    fn hold(&self) -> Self::Hold;
}

pub(crate) struct Vigil<'w, W: Wakefulness> {
    wakefulness: &'w W,
    hold: Cell<Option<W::Hold>>,
}

impl<'w, W: Wakefulness> Vigil<'w, W> {
    pub(crate) fn keep(wakefulness: &'w W) -> Self {
        Self {
            wakefulness,
            hold: Cell::new(Some(wakefulness.hold())),
        }
    }

    pub(crate) fn rest_while<T>(&self, wait: impl FnOnce() -> T) -> T {
        self.hold.set(None);
        let waited = wait();
        self.hold.set(Some(self.wakefulness.hold()));
        waited
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/reply/awake/mod.rs"]
pub(crate) mod tests;
