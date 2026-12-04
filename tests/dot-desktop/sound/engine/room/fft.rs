use super::*;

#[test]
fn a_round_trip_gives_the_signal_back() {
    let fft = Fft::new(64);
    let signal: Vec<Complex> = (0u16..64)
        .map(|index| Complex::new(f32::from(index).sin(), 0.0))
        .collect();
    let mut values = signal.clone();
    fft.forward(&mut values);
    fft.inverse(&mut values);
    for (back, original) in values.iter().zip(&signal) {
        assert!((back.re - original.re).abs() < 1e-5 && back.im.abs() < 1e-5);
    }
}

#[test]
fn a_cosine_lands_in_its_bin() {
    let fft = Fft::new(32);
    let mut values: Vec<Complex> = (0u16..32)
        .map(|index| {
            Complex::new(
                (std::f32::consts::TAU * 4.0 * f32::from(index) / 32.0).cos(),
                0.0,
            )
        })
        .collect();
    fft.forward(&mut values);
    assert!((values[4].re - 16.0).abs() < 1e-3);
    assert!((values[28].re - 16.0).abs() < 1e-3);
    assert!(values[5].re.abs() < 1e-3 && values[3].re.abs() < 1e-3);
}

#[test]
fn the_size_is_a_power_of_two() {
    assert_eq!(Fft::new(1000).size(), 1024);
    assert_eq!(Fft::new(0).size(), 2);
}

#[test]
fn a_slice_of_the_wrong_length_is_left_alone() {
    let fft = Fft::new(8);
    let mut values = vec![Complex::new(1.0, 0.0); 4];
    fft.forward(&mut values);
    assert!(values.iter().all(|value| *value == Complex::new(1.0, 0.0)));
}

#[test]
fn products_follow_complex_arithmetic() {
    let product = Complex::new(1.0, 2.0) * Complex::new(3.0, -1.0);
    assert_eq!(product, Complex::new(5.0, 5.0));
    assert_eq!(
        Complex::new(1.0, 1.0).multiply_add(Complex::new(0.0, 1.0), Complex::new(1.0, 0.0)),
        Complex::new(0.0, 1.0)
    );
}
