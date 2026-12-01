use dot_transcript::{Ink, OPAQUE};

use super::*;

#[test]
fn a_ring_reaches_past_its_radius_by_half_its_width_and_a_margin() {
    let ring = Outline::Ring(Ring::whole([10.0, 20.0], 5.0, 2.0));

    assert_eq!(ring.bounds(), [2.0, 12.0, 18.0, 28.0]);
}

#[test]
fn a_disc_reaches_its_radius_and_a_margin() {
    let disc = Outline::Disc {
        centre: [10.0, 20.0],
        radius: 3.0,
    };

    assert_eq!(disc.bounds(), [5.0, 15.0, 15.0, 25.0]);
}

#[test]
fn a_segment_reaches_both_ends_whichever_way_it_runs() {
    let segment = Outline::Segment {
        from: [30.0, 5.0],
        to: [10.0, 15.0],
        width: 2.0,
    };

    assert_eq!(segment.bounds(), [7.0, 2.0, 33.0, 18.0]);
}

#[test]
fn a_plate_reaches_its_edges_and_a_margin() {
    let plate = Outline::Plate {
        left: 1.0,
        top: 2.0,
        right: 3.0,
        bottom: 4.0,
    };

    assert_eq!(plate.bounds(), [-1.0, 0.0, 5.0, 6.0]);
}

#[test]
fn fading_a_figure_lowers_its_alpha_and_keeps_its_ink() {
    let figure = Figure::new(
        Outline::Disc {
            centre: [0.0, 0.0],
            radius: 1.0,
        },
        Paint::ink(Ink::Live),
    );

    let faded = figure.faded(128);
    let none = figure.faded(0);

    assert_eq!(faded.color.alpha, 128);
    assert_eq!(faded.color.ink, Ink::Live);
    assert_eq!(faded.color.dim, OPAQUE);
    assert_eq!(none.color.alpha, 0);
    assert_eq!(figure.faded(OPAQUE), figure);
}

#[test]
fn a_whole_ring_has_neither_arc_nor_dash() {
    let ring = Ring::whole([0.0, 0.0], 4.0, 1.0);

    assert_eq!(ring.arc, None);
    assert_eq!(ring.dash, None);
}
