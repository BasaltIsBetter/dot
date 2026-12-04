mod fft;

use dot_transcript::to_f32;

use crate::sound::engine::Random;

use self::fft::{Complex, Fft};

pub(crate) const BLOCK: usize = 512;
const REVERB_SECONDS: f64 = 0.9;
const SMOOTHING_START: f64 = 0.9;
const SMOOTHING_FALL: f64 = 0.75;
const DECAY_POWER: i32 = 3;
const GAIN_CALIBRATION_DECIBELS: f64 = -58.0;
const GAIN_CALIBRATION_RATE: f64 = 44_100.0;
const LEAST_POWER: f64 = 0.000_125;
const DECIBELS_TO_AMPLITUDE: f64 = 0.05;
const HEARD: f32 = 1e-9;
const CHANNELS: usize = 2;

type Spectra = [Vec<Complex>; CHANNELS];

#[derive(Debug)]
pub(crate) struct Room {
    fft: Fft,
    response: Vec<Spectra>,
    history: Vec<Spectra>,
    newest: usize,
    input: [Vec<f32>; CHANNELS],
    output: [Vec<f32>; CHANNELS],
    position: usize,
    scratch: Vec<Complex>,
    sum: Vec<Complex>,
    quiet_blocks: usize,
}

impl Room {
    pub(crate) fn new(rate: f64, random: &mut Random) -> Self {
        let impulses: [Vec<f32>; CHANNELS] =
            [0, 1].map(|_| decaying_noise(length_of(rate), random));
        let scale = normalization(&impulses, rate);
        let fft = Fft::new(BLOCK * 2);
        let mut scratch = vec![Complex::default(); BLOCK * 2];
        let partitions = impulses[0].len().div_ceil(BLOCK).max(1);
        let response = (0..partitions)
            .map(|partition| {
                impulses.each_ref().map(|impulse| {
                    let start = (partition * BLOCK).min(impulse.len());
                    let end = (start + BLOCK).min(impulse.len());
                    scratch.fill(Complex::default());
                    for (slot, sample) in scratch.iter_mut().zip(&impulse[start..end]) {
                        *slot = Complex::new(sample * scale, 0.0);
                    }
                    fft.forward(&mut scratch);
                    scratch[..=BLOCK].to_vec()
                })
            })
            .collect();
        let silent = || [0, 1].map(|_| vec![Complex::default(); BLOCK + 1]);
        Self {
            fft,
            response,
            history: (0..partitions).map(|_| silent()).collect(),
            newest: 0,
            input: [0, 1].map(|_| vec![0.0; BLOCK * 2]),
            output: [0, 1].map(|_| vec![0.0; BLOCK]),
            position: 0,
            scratch,
            sum: vec![Complex::default(); BLOCK + 1],
            quiet_blocks: usize::MAX,
        }
    }

    pub(crate) fn next(&mut self, sample: [f32; CHANNELS]) -> [f32; CHANNELS] {
        let heard = [self.output[0][self.position], self.output[1][self.position]];
        for (channel, value) in sample.into_iter().enumerate() {
            self.input[channel][BLOCK + self.position] = value;
        }
        self.position += 1;
        if self.position == BLOCK {
            self.position = 0;
            self.convolve();
        }
        heard
    }

    pub(crate) const fn is_silent(&self) -> bool {
        self.quiet_blocks > self.response.len()
    }

    fn convolve(&mut self) {
        let loud = self
            .input
            .iter()
            .any(|samples| samples[BLOCK..].iter().any(|sample| sample.abs() > HEARD));
        self.quiet_blocks = if loud {
            0
        } else {
            self.quiet_blocks.saturating_add(1)
        };
        if self.is_silent() {
            self.output.iter_mut().for_each(|samples| samples.fill(0.0));
            return;
        }
        let partitions = self.response.len();
        self.newest = (self.newest + partitions - 1) % partitions;
        for channel in 0..CHANNELS {
            self.convolve_channel(channel);
        }
    }

    fn convolve_channel(&mut self, channel: usize) {
        let partitions = self.response.len();
        for (slot, sample) in self.scratch.iter_mut().zip(&self.input[channel]) {
            *slot = Complex::new(*sample, 0.0);
        }
        self.fft.forward(&mut self.scratch);
        self.history[self.newest][channel].copy_from_slice(&self.scratch[..=BLOCK]);

        self.sum.fill(Complex::default());
        for (partition, response) in self.response.iter().enumerate() {
            let heard = &self.history[(self.newest + partition) % partitions][channel];
            for ((sum, heard), response) in self.sum.iter_mut().zip(heard).zip(&response[channel]) {
                *sum = heard.multiply_add(*response, *sum);
            }
        }

        self.scratch[..=BLOCK].copy_from_slice(&self.sum);
        for bin in 1..BLOCK {
            self.scratch[BLOCK * 2 - bin] = self.sum[bin].conjugate();
        }
        self.fft.inverse(&mut self.scratch);
        for (out, value) in self.output[channel].iter_mut().zip(&self.scratch[BLOCK..]) {
            *out = value.re;
        }
        self.input[channel].copy_within(BLOCK.., 0);
    }
}

pub(crate) fn decaying_noise(length: usize, random: &mut Random) -> Vec<f32> {
    let total = f64::from(u32::try_from(length.max(1)).unwrap_or(u32::MAX));
    let mut smoothed = 0.0;
    (0..length)
        .map(|index| {
            let progress = f64::from(u32::try_from(index).unwrap_or(u32::MAX)) / total;
            smoothed +=
                (random.sample() - smoothed) * SMOOTHING_FALL.mul_add(-progress, SMOOTHING_START);
            to_f32(smoothed * (1.0 - progress).powi(DECAY_POWER))
        })
        .collect()
}

pub(crate) fn normalization(impulses: &[Vec<f32>], rate: f64) -> f32 {
    let samples = impulses.iter().map(Vec::len).sum::<usize>().max(1);
    let energy: f64 = impulses
        .iter()
        .flatten()
        .map(|sample| f64::from(*sample).powi(2))
        .sum();
    let power = (energy / f64::from(u32::try_from(samples).unwrap_or(u32::MAX))).sqrt();
    let power = if power.is_finite() {
        power.max(LEAST_POWER)
    } else {
        LEAST_POWER
    };
    let calibration = 10f64.powf(GAIN_CALIBRATION_DECIBELS * DECIBELS_TO_AMPLITUDE);
    to_f32(calibration / power * GAIN_CALIBRATION_RATE / rate)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a few seconds of a positive sample rate, floored"
)]
fn length_of(rate: f64) -> usize {
    (rate * REVERB_SECONDS).floor().max(1.0) as usize
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/sound/engine/room/mod.rs"]
mod tests;
