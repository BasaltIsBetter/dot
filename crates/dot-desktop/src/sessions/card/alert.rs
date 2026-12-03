use std::time::{Duration, Instant};

use crate::app::Parts;
use crate::sessions::Sessions;

const WAITING_TITLE: &str = "?";
const UNREAD_TITLE: &str = "◆";
const ALERT_STEP: Duration = Duration::from_millis(50);

impl<P: Parts> Sessions<P> {
    pub(crate) fn waiting(&self) -> impl Iterator<Item = (usize, Instant)> + '_ {
        self.opened
            .iter()
            .enumerate()
            .filter(|&(index, _)| index != self.active)
            .filter_map(|(index, opened)| {
                let since = opened.conversation.waiting_since()?;
                Some((index, since))
            })
    }

    pub(crate) fn first_waiting(&self) -> Option<usize> {
        self.waiting().next().map(|(index, _)| index)
    }

    pub(crate) fn window_mark(&self) -> Option<&'static str> {
        if self.first_waiting().is_some() {
            return Some(WAITING_TITLE);
        }
        let unread = self
            .opened
            .iter()
            .enumerate()
            .any(|(index, opened)| index != self.active && opened.unread.is_some());
        unread.then_some(UNREAD_TITLE)
    }

    pub(crate) fn next_alert(&self, now: Instant) -> Option<Instant> {
        self.first_waiting().map(|_| now + ALERT_STEP)
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sessions/card/alert.rs"]
mod tests;
