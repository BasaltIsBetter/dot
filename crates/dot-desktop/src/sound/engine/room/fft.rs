use std::f64::consts::TAU;
use std::ops::{Add, Mul, Sub};

use dot_transcript::to_f32;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Complex {
    pub(crate) re: f32,
    pub(crate) im: f32,
}

#[derive(Debug)]
pub(crate) struct Fft {
    twiddles: Vec<Complex>,
    reversed: Vec<usize>,
}

impl Complex {
    pub(crate) const fn new(re: f32, im: f32) -> Self {
        Self { re, im }
    }

    pub(crate) const fn conjugate(self) -> Self {
        Self::new(self.re, -self.im)
    }

    pub(crate) fn multiply_add(self, other: Self, sum: Self) -> Self {
        sum + self * other
    }
}

impl Add for Complex {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.re + other.re, self.im + other.im)
    }
}

impl Sub for Complex {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.re - other.re, self.im - other.im)
    }
}

impl Mul for Complex {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self::new(
            self.re.mul_add(other.re, -self.im * other.im),
            self.re.mul_add(other.im, self.im * other.re),
        )
    }
}

impl Fft {
    pub(crate) fn new(size: usize) -> Self {
        let size = size.next_power_of_two().max(2);
        let bits = size.trailing_zeros();
        let turn = TAU / f64::from(u32::try_from(size).unwrap_or(u32::MAX));
        let twiddles = (0..size / 2)
            .map(|index| {
                let angle = -turn * f64::from(u32::try_from(index).unwrap_or(u32::MAX));
                Complex::new(to_f32(angle.cos()), to_f32(angle.sin()))
            })
            .collect();
        let reversed = (0..size)
            .map(|index| index.reverse_bits() >> (usize::BITS - bits))
            .collect();
        Self { twiddles, reversed }
    }

    pub(crate) fn size(&self) -> usize {
        self.reversed.len()
    }

    pub(crate) fn forward(&self, values: &mut [Complex]) {
        self.transform(values);
    }

    pub(crate) fn inverse(&self, values: &mut [Complex]) {
        for value in values.iter_mut() {
            *value = value.conjugate();
        }
        self.transform(values);
        let scale = 1.0 / to_f32(f64::from(u32::try_from(self.size()).unwrap_or(u32::MAX)));
        for value in values.iter_mut() {
            *value = Complex::new(value.re * scale, -value.im * scale);
        }
    }

    fn transform(&self, values: &mut [Complex]) {
        let size = self.size();
        if values.len() != size {
            return;
        }
        for (index, &reversed) in self.reversed.iter().enumerate() {
            if index < reversed {
                values.swap(index, reversed);
            }
        }
        let mut span = 2;
        while span <= size {
            let half = span / 2;
            let stride = size / span;
            for start in (0..size).step_by(span) {
                for offset in 0..half {
                    let twiddle = self.twiddles[offset * stride];
                    let even = values[start + offset];
                    let odd = values[start + offset + half] * twiddle;
                    values[start + offset] = even + odd;
                    values[start + offset + half] = even - odd;
                }
            }
            span *= 2;
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/sound/engine/room/fft.rs"]
mod tests;
