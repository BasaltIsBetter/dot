use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

#[derive(Clone, Debug, Default)]
pub(crate) struct RecordingWakefulness {
    held: Arc<AtomicUsize>,
    taken: Arc<AtomicUsize>,
}

pub(crate) struct RecordedHold(Arc<AtomicUsize>);

impl RecordingWakefulness {
    pub(crate) fn held(&self) -> usize {
        self.held.load(Ordering::SeqCst)
    }

    pub(crate) fn taken(&self) -> usize {
        self.taken.load(Ordering::SeqCst)
    }
}

impl Wakefulness for RecordingWakefulness {
    type Hold = RecordedHold;

    fn hold(&self) -> RecordedHold {
        self.held.fetch_add(1, Ordering::SeqCst);
        self.taken.fetch_add(1, Ordering::SeqCst);
        RecordedHold(Arc::clone(&self.held))
    }
}

impl Drop for RecordedHold {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

#[test]
fn a_vigil_keeps_the_computer_awake_until_it_ends() {
    let wakefulness = RecordingWakefulness::default();

    let vigil = Vigil::keep(&wakefulness);
    let held_during = wakefulness.held();
    drop(vigil);

    assert_eq!(held_during, 1);
    assert_eq!(wakefulness.held(), 0);
    assert_eq!(wakefulness.taken(), 1);
}

#[test]
fn resting_lets_the_computer_sleep_while_waiting_then_keeps_it_awake_again() {
    let wakefulness = RecordingWakefulness::default();
    let vigil = Vigil::keep(&wakefulness);

    let held_while_waiting = vigil.rest_while(|| wakefulness.held());

    assert_eq!(held_while_waiting, 0);
    assert_eq!(wakefulness.held(), 1);
    assert_eq!(wakefulness.taken(), 2);
}

#[test]
fn resting_hands_back_what_was_waited_for() {
    let wakefulness = RecordingWakefulness::default();
    let vigil = Vigil::keep(&wakefulness);

    assert_eq!(vigil.rest_while(|| "allowed"), "allowed");
}
