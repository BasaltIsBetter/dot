use super::*;

const ROOM: [f32; 2] = [2_000.0, 1_200.0];

#[test]
fn a_model_scale_puts_the_current_model_under_the_hand() {
    let scale = Scale::open(Dial::Model, [1_000.0, 500.0], 2, (ROOM, 1.0));

    assert_eq!(scale.point(2), [1_000.0, 500.0]);
    assert_eq!(scale.point(0), [780.0, 500.0]);
    assert_eq!(scale.end(), [1_110.0, 500.0]);
}

#[test]
fn an_effort_scale_runs_up_from_the_least_thinking() {
    let scale = Scale::open(Dial::Effort, [1_000.0, 500.0], 2, (ROOM, 1.0));

    assert_eq!(scale.point(scale.visual_of(2)), [1_000.0, 500.0]);
    assert_eq!(scale.visual_of(4), 0);
    assert_eq!(scale.visual_of(0), 4);
    assert_eq!(scale.picked([1_000.0, 466.0]), 3);
    assert_eq!(scale.picked([1_000.0, 534.0]), 1);
}

#[test]
fn a_scale_stays_inside_the_window() {
    let left = Scale::open(Dial::Model, [100.0, 500.0], 3, (ROOM, 1.0));
    let right = Scale::open(Dial::Model, [1_990.0, 500.0], 0, (ROOM, 1.0));

    assert_eq!(left.point(0)[0], 80.0);
    assert_eq!(right.end()[0], 1_920.0);
}

#[test]
fn a_window_too_small_for_the_scale_keeps_its_start_off_the_edge() {
    let scale = Scale::open(Dial::Model, [100.0, 100.0], 3, ([200.0, 200.0], 1.0));

    assert_eq!(scale.point(0)[0], 80.0);
}

#[test]
fn the_steps_grow_with_the_scale() {
    let scale = Scale::open(Dial::Model, [1_000.0, 500.0], 0, (ROOM, 2.0));

    assert_eq!(scale.step, 220.0);
}

#[test]
fn the_nearest_step_is_picked_and_the_ends_hold_beyond() {
    let scale = Scale::open(Dial::Model, [1_000.0, 500.0], 0, (ROOM, 1.0));

    assert_eq!(scale.picked([1_054.0, 0.0]), 0);
    assert_eq!(scale.picked([1_056.0, 0.0]), 1);
    assert_eq!(scale.picked([0.0, 0.0]), 0);
    assert_eq!(scale.picked([1_900.0, 0.0]), 3);
}

#[test]
fn each_dial_counts_its_options() {
    assert_eq!(Dial::Model.count(), Model::ALL.len());
    assert_eq!(Dial::Effort.count(), Effort::ALL.len());
    assert!(Dial::Model.is_across());
    assert!(!Dial::Effort.is_across());
}

#[test]
fn counts_become_floats() {
    assert_eq!(float(3), 3.0);
    assert_eq!(float(usize::MAX), f32::from(u16::MAX));
}
