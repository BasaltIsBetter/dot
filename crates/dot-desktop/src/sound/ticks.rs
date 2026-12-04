use std::time::{Duration, Instant};

pub(crate) const WORD_GAP: Duration = Duration::from_millis(30);
pub(crate) const MIN_WORD_GAP: Duration = Duration::from_millis(25);
pub(crate) const MAX_WORD_LAG: Duration = Duration::from_millis(160);
pub(crate) const MAX_ROW_LAG: Duration = Duration::from_millis(60);
const CASCADE_GAP: Duration = Duration::from_millis(45);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Planned {
    pub(crate) delays: Vec<Duration>,
    pub(crate) abandoned: Vec<u64>,
}

#[derive(Debug, Default)]
pub(crate) struct WordTicks {
    next_at: Option<Instant>,
    batches: Vec<Batch>,
}

#[derive(Debug)]
struct Batch {
    sound: u64,
    times: Vec<Instant>,
}

#[derive(Debug, Default)]
pub(crate) struct Cascade {
    last: Option<Instant>,
}

impl WordTicks {
    pub(crate) fn plan(
        &mut self,
        count: u32,
        (sound, lag): (u64, Duration),
        now: Instant,
    ) -> Planned {
        let mut abandoned = Vec::new();
        if count == 0 {
            return Planned {
                delays: Vec::new(),
                abandoned,
            };
        }
        let mut start = self.next_at.map_or(now, |next| next.max(now));
        if start - now > lag.saturating_sub(MIN_WORD_GAP) {
            start = self.after_last_heard(now);
            abandoned = self.batches.drain(..).map(|batch| batch.sound).collect();
        }
        self.batches
            .retain(|batch| batch.times.last().is_some_and(|last| *last > now));

        let room = (now + lag).saturating_duration_since(start);
        let gap = (room / count).clamp(MIN_WORD_GAP, WORD_GAP);
        let fitting = u32::try_from(room.as_nanos() / gap.as_nanos())
            .unwrap_or(u32::MAX)
            .saturating_add(1);
        let tick_count = count.min(fitting);
        let times: Vec<Instant> = (0..tick_count).map(|tick| start + gap * tick).collect();
        let delays = times.iter().map(|time| *time - now).collect();

        self.next_at = Some(start + gap * tick_count);
        self.batches.push(Batch { sound, times });
        Planned { delays, abandoned }
    }

    fn after_last_heard(&self, now: Instant) -> Instant {
        self.batches
            .iter()
            .flat_map(|batch| batch.times.iter())
            .filter(|time| **time <= now)
            .map(|time| *time + MIN_WORD_GAP)
            .fold(now, Instant::max)
    }
}

impl Cascade {
    pub(crate) fn next(&mut self, now: Instant) -> Duration {
        let at = self.last.map_or(now, |last| (last + CASCADE_GAP).max(now));
        self.last = Some(at);
        at - now
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-desktop/sound/ticks.rs"]
mod tests;
