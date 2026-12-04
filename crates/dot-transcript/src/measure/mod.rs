mod calibration;
mod spark;

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::measure::calibration::to_f64;
use crate::measure::spark::{SAMPLE_EVERY, cells_for, rates_over, sample_count};

pub use self::calibration::Calibration;
pub use self::spark::{SPARK_CELLS, SPARK_COLUMNS, Spark};

const RATE_WINDOW: Duration = Duration::from_secs(1);
const KEPT: Duration = Duration::from_secs(6);
const TICK: Duration = Duration::from_millis(100);
const SHORTEST_REPLY: Duration = Duration::from_millis(1);

/// What one reply of Claude measured: what the instrument beside the reading line shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measures {
    /// Tokens Claude wrote: exact for each message of the reply Claude counted, estimated from
    /// what it writes for the message in progress, its tool calls' input included, exact for the
    /// whole reply once it ended; with those its agents wrote, counted as they come.
    pub tokens: u64,
    /// Tokens per second: over the last second while Claude writes; once the reply ended, its
    /// tokens over its whole time, from the prompt sent, so that it never counts tokens Claude
    /// wrote out of sight (thinking, tool calls) as written in the moments its text showed.
    /// `None` before anything was written, and for a reply that ended without a token.
    pub rate: Option<u64>,
    /// From the prompt sent to the end of the reply, or to now while it lasts.
    pub elapsed: Duration,
    /// The rate, a column per fifth of a second.
    pub spark: Spark,
}

/// The measures of a reply Claude writes, piece by piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Meter {
    sent: Instant,
    first: Option<Instant>,
    ended: Option<Instant>,
    estimated: f64,
    counted_messages: u64,
    exact: Option<u64>,
    characters: u64,
    counted: u64,
    arrivals: VecDeque<(Instant, f64)>,
    settled: Option<Measures>,
}

impl Meter {
    /// Starts measuring the reply to a prompt sent at `sent`.
    #[must_use]
    pub const fn new(sent: Instant) -> Self {
        Self {
            sent,
            first: None,
            ended: None,
            estimated: 0.0,
            counted_messages: 0,
            exact: None,
            characters: 0,
            counted: 0,
            arrivals: VecDeque::new(),
            settled: None,
        }
    }

    /// Counts a piece of `characters` characters Claude showed at `now`, worth what
    /// `calibration` says; nothing once the reply ended.
    pub fn hear(&mut self, characters: usize, calibration: &Calibration, now: Instant) {
        if self.ended.is_some() || characters == 0 {
            return;
        }
        let tokens = calibration.tokens_for(characters);
        self.estimated += tokens;
        self.characters = self
            .characters
            .saturating_add(u64::try_from(characters).unwrap_or(u64::MAX));
        self.arrive(tokens, now);
    }

    /// Counts `tokens` that were counted already, such as those an agent Claude started wrote,
    /// at `now`; on top of the reply's own, and nothing once the reply ended.
    pub fn hear_tokens(&mut self, tokens: u64, now: Instant) {
        if self.ended.is_some() || tokens == 0 {
            return;
        }
        self.counted = self.counted.saturating_add(tokens);
        self.arrive(to_f64(tokens), now);
    }

    /// Settles the estimate with the `tokens` Claude counted for a message of the reply that
    /// just ended, at `now`: what it wrote out of sight is counted from then on, without
    /// counting it as written in this moment.
    pub fn count(&mut self, tokens: u64, now: Instant) {
        if self.ended.is_some() || tokens == 0 {
            return;
        }
        self.first.get_or_insert(now);
        self.counted_messages = self.counted_messages.saturating_add(tokens);
        self.estimated = 0.0;
    }

    fn arrive(&mut self, tokens: f64, now: Instant) {
        self.first.get_or_insert(now);
        self.arrivals.push_back((now, tokens));
        while self
            .arrivals
            .front()
            .is_some_and(|(at, _)| now.saturating_duration_since(*at) > KEPT)
        {
            self.arrivals.pop_front();
        }
    }

    /// Ends the reply at `now`, with the tokens Claude counted for it when it did.
    pub fn end(&mut self, exact: Option<u64>, now: Instant) {
        if self.ended.is_some() {
            return;
        }
        self.ended = Some(now);
        self.exact = exact.filter(|&tokens| tokens > 0);
        self.settled = Some(self.measured(now));
        self.arrivals = VecDeque::new();
    }

    /// Returns whether Claude still writes the reply.
    #[must_use]
    pub const fn is_live(&self) -> bool {
        self.ended.is_none()
    }

    /// Returns how many characters Claude showed, and the tokens it counted for the reply once
    /// it ended, if it did; those counted already ([`Meter::hear_tokens`]) are in neither.
    #[must_use]
    pub const fn counted(&self) -> (u64, Option<u64>) {
        (self.characters, self.exact)
    }

    /// Returns the measures at `now`; those of an ended reply no longer change, and are worked
    /// out once.
    #[must_use]
    pub fn measures(&self, now: Instant) -> Measures {
        self.settled.unwrap_or_else(|| self.measured(now))
    }

    /// Returns whether the newest column of the spark still flashes at `now`: only while Claude
    /// writes, and only when the column is lit.
    #[must_use]
    pub fn is_flashing(&self, now: Instant) -> bool {
        let Some(first) = self.first.filter(|_| self.ended.is_none()) else {
            return false;
        };
        let samples = sample_count(now.saturating_duration_since(first));
        if samples == 0 {
            return false;
        }
        let taken_at = first + SAMPLE_EVERY * samples;
        spark::flashes(taken_at, now) && cells_for(self.written_over(taken_at)) > 0
    }

    fn measured(&self, now: Instant) -> Measures {
        let until = self.ended.unwrap_or(now);
        let own = self.exact.unwrap_or_else(|| {
            self.counted_messages
                .saturating_add(to_count(self.estimated))
        });
        let tokens = own.saturating_add(self.counted);
        Measures {
            tokens,
            rate: self.rate(tokens, until),
            elapsed: until.saturating_duration_since(self.sent),
            spark: self.spark(until, now),
        }
    }

    /// Returns when the measures change next, while Claude writes: the next tenth of a second.
    #[must_use]
    pub fn next_change(&self, now: Instant) -> Option<Instant> {
        if self.ended.is_some() {
            return None;
        }
        let elapsed = now.saturating_duration_since(self.sent);
        let ticks = elapsed.as_millis() / TICK.as_millis() + 1;
        Some(self.sent + TICK * u32::try_from(ticks).unwrap_or(u32::MAX))
    }

    fn rate(&self, tokens: u64, until: Instant) -> Option<u64> {
        if self.ended.is_none() {
            self.first?;
            return Some(to_count(self.written_over(until)));
        }
        if tokens == 0 {
            return None;
        }
        let lasted = until
            .saturating_duration_since(self.sent)
            .max(SHORTEST_REPLY);
        Some(to_count(to_f64(tokens) / lasted.as_secs_f64()))
    }

    fn written_over(&self, until: Instant) -> f64 {
        self.arrivals
            .iter()
            .filter(|(at, _)| *at <= until && until.saturating_duration_since(*at) < RATE_WINDOW)
            .map(|(_, tokens)| tokens)
            .sum::<f64>()
            / RATE_WINDOW.as_secs_f64()
    }

    fn spark(&self, until: Instant, now: Instant) -> Spark {
        let Some(first) = self.first else {
            return Spark::default();
        };
        let samples = sample_count(until.saturating_duration_since(first));
        let (rates, shown) = rates_over(&self.arrivals, first, samples, RATE_WINDOW);
        let newest = (self.ended.is_none() && samples > 0).then(|| first + SAMPLE_EVERY * samples);
        Spark::of(&rates[..shown], newest, now)
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a count is rounded and floored at zero first, and a float cast to u64 saturates"
)]
fn to_count(value: f64) -> u64 {
    value.round().max(0.0) as u64
}

#[cfg(test)]
#[path = "../../../../tests/dot-transcript/measure/mod.rs"]
mod tests;
