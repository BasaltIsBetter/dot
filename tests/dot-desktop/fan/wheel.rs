use super::*;

const ORIGIN: [f32; 2] = [500.0, 400.0];

fn toward(degrees: f32, distance: f32) -> [f32; 2] {
    point_at(ORIGIN, degrees, distance)
}

#[test]
fn the_sectors_keep_their_places_clear_up_effort_and_model_below_skills_left() {
    let degrees: Vec<f32> = sectors(None).iter().map(|sector| sector.degrees).collect();

    assert_eq!(degrees, [-90.0, 60.0, 120.0, 180.0]);
    assert_eq!(
        sectors(None).map(|sector| sector.choice),
        [Choice::Clear, Choice::Effort, Choice::Model, Choice::Skills]
    );
}

#[test]
fn only_clearing_carries_the_refusal() {
    let refused = sectors(Some(Text::FanNothingToClear));

    assert_eq!(refused[0].refusal, Some(Text::FanNothingToClear));
    assert_eq!(refused[1].refusal, None);
    assert_eq!(refused[2].refusal, None);
    assert_eq!(refused[3].refusal, None);
}

#[test]
fn nothing_is_aimed_at_inside_the_dead_zone() {
    let aimed = aim(&sectors(None), ORIGIN, toward(-90.0, 23.0), 1.0);

    assert_eq!(aimed.sector, None);
    assert!(!aimed.passed);
}

#[test]
fn a_sector_is_aimed_at_past_the_dead_zone_and_passed_at_the_gate() {
    let sectors = sectors(None);

    let before = aim(&sectors, ORIGIN, toward(-90.0, 24.0), 1.0);
    let past = aim(&sectors, ORIGIN, toward(-90.0, 96.0), 1.0);

    assert_eq!(before.sector, Some(0));
    assert!(!before.passed);
    assert_eq!(past.sector, Some(0));
    assert!(past.passed);
}

#[test]
fn distances_grow_with_the_scale() {
    let aimed = aim(&sectors(None), ORIGIN, toward(120.0, 100.0), 2.0);

    assert_eq!(aimed.sector, Some(2));
    assert!(!aimed.passed);
}

#[test]
fn a_refused_sector_is_aimed_at_but_never_passed() {
    let aimed = aim(
        &sectors(Some(Text::FanWaitForReply)),
        ORIGIN,
        toward(-90.0, 200.0),
        1.0,
    );

    assert_eq!(aimed.sector, Some(0));
    assert!(!aimed.passed);
}

#[test]
fn the_nearest_sector_within_45_degrees_is_aimed_at() {
    let sectors = sectors(None);

    assert_eq!(
        aim(&sectors, ORIGIN, toward(85.0, 50.0), 1.0).sector,
        Some(1)
    );
    assert_eq!(
        aim(&sectors, ORIGIN, toward(95.0, 50.0), 1.0).sector,
        Some(2)
    );
    assert_eq!(
        aim(&sectors, ORIGIN, toward(-45.0, 50.0), 1.0).sector,
        Some(0)
    );
    assert_eq!(aim(&sectors, ORIGIN, toward(-44.0, 50.0), 1.0).sector, None);
    assert_eq!(
        aim(&sectors, ORIGIN, toward(180.0, 50.0), 1.0).sector,
        Some(3)
    );
    assert_eq!(
        aim(&sectors, ORIGIN, toward(-136.0, 50.0), 1.0).sector,
        Some(3)
    );
    assert_eq!(
        aim(&sectors, ORIGIN, toward(160.0, 50.0), 1.0).sector,
        Some(3)
    );
    assert_eq!(
        aim(&sectors, ORIGIN, toward(140.0, 50.0), 1.0).sector,
        Some(2)
    );
    assert_eq!(
        aim(&sectors, ORIGIN, toward(30.0, 50.0), 1.0).sector,
        Some(1)
    );
    assert_eq!(aim(&sectors, ORIGIN, toward(10.0, 50.0), 1.0).sector, None);
}

#[test]
fn angles_wrap_around_the_turn() {
    assert!((gap(-90.0, 270.0)).abs() < 0.001);
    assert!((gap(170.0, -170.0) - 20.0).abs() < 0.001);
    assert!((gap(0.0, 180.0) - 180.0).abs() < 0.001);
}

#[test]
fn an_arc_stops_short_of_its_neighbours() {
    let sectors = sectors(None);

    assert!((arc_half_degrees(&sectors, 0) - 38.0).abs() < 0.001);
    assert!((arc_half_degrees(&sectors, 1) - 26.0).abs() < 0.001);
    assert!((arc_half_degrees(&sectors, 2) - 26.0).abs() < 0.001);
}

#[test]
fn points_lie_on_their_angle_down_the_screen() {
    let [x, y] = point_at([0.0, 0.0], 90.0, 10.0);

    assert!(x.abs() < 0.001 && (y - 10.0).abs() < 0.001);
}

#[test]
fn each_choice_has_its_glyph_and_name() {
    assert_eq!(Choice::Clear.glyph(), "⌫");
    assert_eq!(Choice::Effort.glyph(), "◇");
    assert_eq!(Choice::Model.glyph(), "◆");
    assert_eq!(Choice::Clear.label(), Text::FanClear);
    assert_eq!(Choice::Effort.label(), Text::FanEffort);
    assert_eq!(Choice::Model.label(), Text::FanModel);
}
