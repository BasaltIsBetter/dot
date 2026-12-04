const THRESHOLD_DECIBELS: f64 = -14.0;
const KNEE_DECIBELS: f64 = 6.0;
const RATIO: f64 = 6.0;
const ATTACK_SECONDS: f64 = 0.001;
const RELEASE_SECONDS: f64 = 0.08;
const MAKEUP_EXPONENT: f64 = 0.6;
const DECIBELS_PER_DECADE: f64 = 20.0;
const QUIETEST: f64 = 1e-9;

#[derive(Debug)]
pub(crate) struct Limiter {
    attack: f64,
    release: f64,
    reduction: f64,
    makeup: f64,
}

impl Limiter {
    pub(crate) fn new(rate: f64) -> Self {
        let full_range = amplitude(curve(0.0));
        Self {
            attack: smoothing(ATTACK_SECONDS, rate),
            release: smoothing(RELEASE_SECONDS, rate),
            reduction: 0.0,
            makeup: full_range.recip().powf(MAKEUP_EXPONENT),
        }
    }

    pub(crate) fn next(&mut self, [left, right]: [f64; 2]) -> [f64; 2] {
        let level = left.abs().max(right.abs()).max(QUIETEST);
        let input = decibels(level);
        let target = curve(input) - input;
        let coefficient = if target < self.reduction {
            self.attack
        } else {
            self.release
        };
        self.reduction = target + (self.reduction - target) * coefficient;
        let gain = amplitude(self.reduction) * self.makeup;
        [left * gain, right * gain]
    }
}

pub(crate) fn curve(input: f64) -> f64 {
    let over = input - THRESHOLD_DECIBELS;
    let slope = RATIO.recip() - 1.0;
    if over <= 0.0 {
        return input;
    }
    if over < KNEE_DECIBELS {
        return slope.mul_add(over * over / (2.0 * KNEE_DECIBELS), input);
    }
    let knee_end = slope.mul_add(KNEE_DECIBELS / 2.0, THRESHOLD_DECIBELS + KNEE_DECIBELS);
    knee_end + (over - KNEE_DECIBELS) / RATIO
}

fn smoothing(seconds: f64, rate: f64) -> f64 {
    (-1.0 / (seconds * rate)).exp()
}

fn decibels(level: f64) -> f64 {
    DECIBELS_PER_DECADE * level.log10()
}

fn amplitude(decibels: f64) -> f64 {
    10f64.powf(decibels / DECIBELS_PER_DECADE)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sound/engine/limiter.rs"]
mod tests;
