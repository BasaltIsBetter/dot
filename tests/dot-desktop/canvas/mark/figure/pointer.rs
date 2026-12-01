use dot_transcript::Ink;
use winit::dpi::PhysicalPosition;

use super::*;
use crate::canvas::mark::figure::Outline;

#[test]
fn the_pointer_is_a_ring_of_16_points_in_secondary_ink() {
    let pointer = Pointer::at(PhysicalPosition::new(100.5, 40.25), 1.0, false);

    let figure = pointer.figure();

    assert_eq!(
        figure.outline,
        Outline::Ring(Ring::whole([100.5, 40.25], 7.5, 1.0))
    );
    assert_eq!(figure.color, Paint::ink(Ink::Secondary));
}

#[test]
fn the_ring_grows_with_the_scale() {
    let pointer = Pointer::at(PhysicalPosition::new(0.0, 0.0), 2.0, false);

    assert_eq!(
        pointer.figure().outline,
        Outline::Ring(Ring::whole([0.0, 0.0], 15.0, 2.0))
    );
}

#[test]
fn a_live_pointer_takes_the_live_colour() {
    let pointer = Pointer::at(PhysicalPosition::new(0.0, 0.0), 1.0, true);

    assert_eq!(pointer.figure().color, Paint::ink(Ink::Live));
}
