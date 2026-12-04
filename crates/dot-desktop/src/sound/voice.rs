const NOISE_ATTACK_SECONDS: f64 = 0.001;
const TONE_ATTACK_SECONDS: f64 = 0.002;
const DEFAULT_FILTER_Q: f64 = 2.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Wave {
    #[default]
    Sine,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Filter {
    Bandpass,
    Highpass,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Voice {
    pub(crate) frequency: f64,
    pub(crate) glide_to: Option<f64>,
    pub(crate) glide: Option<f64>,
    pub(crate) wave: Wave,
    pub(crate) filter: Option<Filter>,
    pub(crate) q: f64,
    pub(crate) index: Option<f64>,
    pub(crate) delay: f64,
    pub(crate) attack: Option<f64>,
    pub(crate) decay: f64,
    pub(crate) gain: f64,
    pub(crate) pan: Option<f64>,
    pub(crate) wet: f64,
}

impl Voice {
    pub(crate) const fn tone(frequency: f64, decay: f64, gain: f64) -> Self {
        Self {
            frequency,
            glide_to: None,
            glide: None,
            wave: Wave::Sine,
            filter: None,
            q: DEFAULT_FILTER_Q,
            index: None,
            delay: 0.0,
            attack: None,
            decay,
            gain,
            pan: None,
            wet: 0.0,
        }
    }

    pub(crate) const fn noise(filter: Filter, frequency: f64, decay: f64, gain: f64) -> Self {
        Self {
            filter: Some(filter),
            ..Self::tone(frequency, decay, gain)
        }
    }

    pub(crate) const fn square(self) -> Self {
        Self {
            wave: Wave::Square,
            ..self
        }
    }

    pub(crate) const fn glide_to(self, frequency: f64, seconds: f64) -> Self {
        Self {
            glide_to: Some(frequency),
            glide: Some(seconds),
            ..self
        }
    }

    pub(crate) const fn q(self, q: f64) -> Self {
        Self { q, ..self }
    }

    pub(crate) const fn fm(self, index: f64) -> Self {
        Self {
            index: Some(index),
            ..self
        }
    }

    pub(crate) const fn delayed(self, seconds: f64) -> Self {
        Self {
            delay: seconds,
            ..self
        }
    }

    pub(crate) const fn attack(self, seconds: f64) -> Self {
        Self {
            attack: Some(seconds),
            ..self
        }
    }

    pub(crate) const fn decay(self, seconds: f64) -> Self {
        Self {
            decay: seconds,
            ..self
        }
    }

    pub(crate) const fn wet(self, share: f64) -> Self {
        Self { wet: share, ..self }
    }

    pub(crate) fn panned(self, pan: f64) -> Self {
        Self {
            pan: Some(self.pan.unwrap_or(pan)),
            ..self
        }
    }

    pub(crate) fn attack_seconds(&self) -> f64 {
        self.attack.unwrap_or(if self.filter.is_some() {
            NOISE_ATTACK_SECONDS
        } else {
            TONE_ATTACK_SECONDS
        })
    }

    pub(crate) fn seconds(&self) -> f64 {
        self.attack_seconds() + self.decay
    }
}
