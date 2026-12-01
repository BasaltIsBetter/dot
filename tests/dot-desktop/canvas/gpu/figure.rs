use std::f32::consts::PI;

use super::*;
use crate::canvas::mark::{Arc, Paint, Ring};
use dot_transcript::Ink;

const FRAME: [f32; 2] = [200.0, 100.0];

fn floats(bytes: &[u8]) -> Vec<f32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| f32::from_ne_bytes(*chunk))
        .collect()
}

fn vertices_of(outline: &Outline) -> Vec<Vec<f32>> {
    let mut bytes = Vec::new();
    push_figure(&mut bytes, outline, FRAME, [1.0, 0.5, 0.25, 1.0]);
    floats(&bytes)
        .as_chunks::<FLOATS_PER_VERTEX>()
        .0
        .iter()
        .map(|vertex| vertex.to_vec())
        .collect()
}

#[test]
fn a_figure_is_six_vertices_covering_its_bounds() {
    let vertices = vertices_of(&Outline::Plate {
        left: 2.0,
        top: 2.0,
        right: 198.0,
        bottom: 98.0,
    });

    assert_eq!(vertices.len(), 6);
    let corners: Vec<[f32; 2]> = vertices
        .iter()
        .map(|vertex| [vertex[0], vertex[1]])
        .collect();
    assert_eq!(
        corners,
        [
            [-1.0, 1.0],
            [1.0, 1.0],
            [-1.0, -1.0],
            [-1.0, -1.0],
            [1.0, 1.0],
            [1.0, -1.0]
        ]
    );
    assert_eq!(vertices[0][2..6], [1.0, 0.5, 0.25, 1.0]);
}

#[test]
fn a_whole_ring_has_a_half_turn_arc_and_no_dash() {
    let vertices = vertices_of(&Outline::Ring(Ring::whole([50.0, 40.0], 10.0, 2.0)));

    assert_eq!(
        vertices[0][6..14],
        [RING, 50.0, 40.0, 10.0, 1.0, 0.0, PI, NO_DASH]
    );
}

#[test]
fn a_dashed_arc_carries_its_middle_half_and_dash() {
    let ring = Ring {
        arc: Some(Arc {
            middle: 1.0,
            half: 0.25,
        }),
        dash: Some(3.0),
        ..Ring::whole([50.0, 40.0], 10.0, 1.0)
    };

    let vertices = vertices_of(&Outline::Ring(ring));

    assert_eq!(
        vertices[5][6..14],
        [RING, 50.0, 40.0, 10.0, 0.5, 1.0, 0.25, 3.0]
    );
}

#[test]
fn discs_segments_and_plates_carry_their_own_kind() {
    let disc = vertices_of(&Outline::Disc {
        centre: [1.0, 2.0],
        radius: 3.0,
    });
    let segment = vertices_of(&Outline::Segment {
        from: [1.0, 2.0],
        to: [3.0, 4.0],
        width: 2.0,
    });
    let plate = vertices_of(&Outline::Plate {
        left: 1.0,
        top: 2.0,
        right: 3.0,
        bottom: 4.0,
    });

    assert_eq!(disc[0][6..10], [DISC, 1.0, 2.0, 3.0]);
    assert_eq!(
        segment[0][6..14],
        [SEGMENT, 1.0, 2.0, 1.0, 3.0, 4.0, 0.0, 0.0]
    );
    assert_eq!(plate[0][6..14], [PLATE, 1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0]);
}

#[test]
fn faded_figures_carry_their_alpha() {
    let paint = Paint::ink(Ink::Full).faded(0);

    assert!(color(paint, dot_transcript::Palette::default(), false)[3].abs() < f32::EPSILON);
}
