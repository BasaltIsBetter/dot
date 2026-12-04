use super::*;

const RAIL: bool = true;
const NO_RAIL: bool = false;

#[test]
fn shows_the_rail_from_eleven_hundred_points_on_a_screen_tall_enough() {
    let railed = Arrangement::of([1_100.0, 480.0], RAIL);

    assert_eq!(railed.room, Room::Railed);
    assert!(!railed.compact);
    assert!(!railed.ribbon);
}

#[test]
fn trades_the_rail_for_the_ribbon_just_under_eleven_hundred_points() {
    let ribbon = Arrangement::of([1_099.9, 800.0], RAIL);

    assert_eq!(ribbon.room, Room::Wide);
    assert!(!ribbon.compact);
    assert!(ribbon.ribbon);
}

#[test]
fn keeps_the_ribbon_alone_down_to_six_hundred_and_forty_points() {
    let ribbon = Arrangement::of([640.0, 480.0], RAIL);

    assert_eq!(ribbon.room, Room::Narrow);
    assert!(!ribbon.compact);
    assert!(ribbon.ribbon);
}

#[test]
fn turns_compact_under_six_hundred_and_forty_points_wide() {
    let compact = Arrangement::of([639.9, 800.0], RAIL);

    assert!(compact.compact);
    assert!(compact.ribbon);
    assert_eq!(compact.room, Room::Narrow);
}

#[test]
fn turns_compact_under_four_hundred_and_eighty_points_high_even_on_a_wide_screen() {
    let compact = Arrangement::of([1_600.0, 479.9], RAIL);

    assert!(compact.compact);
    assert!(compact.ribbon);
    assert!(!compact.room.has_rail());
    assert!(!compact.room.has_gutter());
}

#[test]
fn shows_no_ribbon_when_the_user_hid_the_rail() {
    let wide = Arrangement::of([1_600.0, 900.0], NO_RAIL);
    let compact = Arrangement::of([500.0, 400.0], NO_RAIL);

    assert_eq!(wide.room, Room::Wide);
    assert!(!wide.ribbon);
    assert!(compact.compact);
    assert!(!compact.ribbon);
}

#[test]
fn leaves_fourteen_points_on_each_side_when_compact() {
    assert_eq!(
        Arrangement::of([600.0, 800.0], RAIL).reserves(),
        [14.0, 14.0]
    );
    assert_eq!(
        Arrangement::of([700.0, 800.0], RAIL).reserves(),
        [48.0, 48.0]
    );
    assert_eq!(
        Arrangement::of([1_200.0, 800.0], RAIL).reserves(),
        [200.0, 440.0]
    );
}
