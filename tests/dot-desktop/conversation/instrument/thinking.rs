use winit::dpi::PhysicalSize;

use super::*;
use crate::app::tests::IdTranslator;

fn after(since: Instant, milliseconds: u64) -> Instant {
    since + Duration::from_millis(milliseconds)
}

fn at(milliseconds: u64) -> Thinking {
    let since = Instant::now();
    Thinking::at(since, Some(Effort::High), after(since, milliseconds))
}

#[test]
fn gives_each_effort_its_time_to_think() {
    assert_eq!(budget(Some(Effort::Low)), Duration::from_millis(1_800));
    assert_eq!(budget(Some(Effort::Medium)), Duration::from_millis(3_200));
    assert_eq!(budget(Some(Effort::High)), Duration::from_millis(4_800));
    assert_eq!(
        budget(Some(Effort::ExtraHigh)),
        Duration::from_millis(5_900)
    );
    assert_eq!(budget(Some(Effort::Max)), Duration::from_millis(7_000));
    assert_eq!(budget(None), budget(Some(Effort::High)));
}

#[test]
fn reads_thinks_compares_then_writes_and_thinks_on_past_its_time() {
    let label = |milliseconds| at(milliseconds).phase.label;

    assert_eq!(label(0), Text::ThinkingReads);
    assert_eq!(label(960), Text::ThinkingReads);
    assert_eq!(label(961), Text::ThinkingThinks);
    assert_eq!(label(2_640), Text::ThinkingThinks);
    assert_eq!(label(2_641), Text::ThinkingCompares);
    assert_eq!(label(3_841), Text::ThinkingWrites);
    assert_eq!(label(4_800), Text::ThinkingWrites);
    assert_eq!(label(4_801), Text::ThinkingThinks);
    assert_eq!(at(9_000).phase, OVERTIME);
}

#[test]
fn turns_each_phase_s_own_frames_at_its_own_pace() {
    assert_eq!(at(0).frame, '⠁');
    assert_eq!(at(89).frame, '⠁');
    assert_eq!(at(90).frame, '⠂');
    assert_eq!(
        at(3_000).frame,
        COMPARES.chars().nth(3_000 / 140 % 4).unwrap()
    );
    assert_eq!(
        at(4_000).frame,
        WRITES.chars().nth(4_000 / 70 % 12).unwrap()
    );
}

#[test]
fn wakes_for_the_next_frame_or_the_next_phase_whichever_comes_first() {
    let since = Instant::now();
    let thinking =
        |milliseconds| Thinking::at(since, Some(Effort::High), after(since, milliseconds));

    assert_eq!(thinking(0).next_change(), after(since, 90));
    assert_eq!(thinking(950).next_change(), after(since, 960));
    assert_eq!(thinking(9_000).next_change(), after(since, 9_040));
    assert!(thinking(960).next_change() > after(since, 960));
}

#[test]
fn rises_in_at_the_start_of_each_phase() {
    let since = Instant::now();
    let thinking = Thinking::at(since, Some(Effort::High), after(since, 1_000));

    assert_eq!(thinking.began, after(since, 960));
    assert!(thinking.is_arriving(after(since, 1_000)));
    assert!(!thinking.is_arriving(after(since, 1_320)));
}

#[test]
fn draws_a_braille_frame_dot_by_dot() {
    let colour = Paint::ink(Ink::Full);

    let three = spinner('⠋', [100.0, 50.0], 3.0, colour);
    let all = spinner('⣿', [100.0, 50.0], 3.0, colour);

    assert_eq!(three.len(), 3);
    assert_eq!(all.len(), 8);
    for dot in &all {
        assert_eq!((dot.width, dot.height), (3.0, 3.0));
        assert!(dot.left >= 91.0 && dot.left + dot.width <= 100.0);
        assert!(dot.top >= 50.0 && dot.top + dot.height <= 71.0);
    }
    let lefts: Vec<f32> = three.iter().map(|dot| dot.left).collect();
    assert_eq!(lefts, [91.0, 91.0, 97.0]);
}

#[test]
fn fills_the_half_of_the_disc_each_compare_frame_names() {
    let colour = Paint::ink(Ink::Full);
    let ink_in = |frame, left_half: bool| {
        half_disc(frame, [100.0, 50.0], 3.0, colour)
            .iter()
            .filter(|pixel| (pixel.left + 0.5 < 89.5) == left_half)
            .count()
    };

    assert!(ink_in('◐', true) > ink_in('◐', false));
    assert!(ink_in('◑', false) > ink_in('◑', true));
    let disc = half_disc('◓', [100.0, 50.0], 3.0, colour);
    assert!(
        disc.iter()
            .all(|pixel| pixel.left >= 78.0 && pixel.left < 100.0)
    );
    assert!(
        disc.iter()
            .all(|pixel| pixel.top >= 50.0 && pixel.top < 72.0)
    );
}

#[test]
fn writes_the_phase_beside_the_instrument_and_its_spinner_in_the_value_column() {
    let layout = Layout::reflowed(PhysicalSize::new(2_000, 1_400), 2.0);
    let stage = Stage::of(&layout);
    let grid = Grid {
        label_right: 300.0,
        value_left: 320.0,
        first_top: 400.0,
        row: 44.0,
    };
    let reading = Reading {
        measures: None,
        heat: u8::MAX,
        alpha: u8::MAX,
        values_alpha: u8::MAX,
    };
    let since = Instant::now();
    let thinking = Thinking::at(since, Some(Effort::High), after(since, 3_000));
    let now = after(since, 3_000);

    let (pane, marks) = thinking.drawn(
        (&reading, &grid, 3.0),
        (&stage, &layout),
        now,
        &IdTranslator,
    );

    let label = &pane.lines[0].line.spans[0];
    assert_eq!(label.text, Text::ThinkingCompares.id());
    let width = layout.advance_of(TextSize::Small) * cells(columns(&label.text));
    assert!((pane.left + width - 300.0).abs() < 0.5);
    assert_ne!(marks, Vec::new());
    let right = 320.0 + cells(VALUE_COLUMNS) * layout.advance_of(TextSize::Small);
    assert!(marks.iter().all(|mark| mark.left + mark.width <= right));
    assert!(marks.iter().all(|mark| mark.top >= 400.0 + 3.0 * 44.0));
    assert!(marks.iter().all(|mark| mark.top < 400.0 + 4.0 * 44.0));
}
