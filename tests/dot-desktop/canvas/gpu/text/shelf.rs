use std::slice;

use glyphon::cosmic_text::LayoutGlyph;

use super::*;
use crate::canvas::gpu::text::Typesetter;
use dot_transcript::{Ink, Line, Span};

const METRICS: Metrics = Metrics::new(13.0, 20.0);
const ADVANCE: f32 = 7.8;
const NEAR: f32 = 1e-4;
const RIGHT: i32 = 256;

fn font_system() -> FontSystem {
    Typesetter::new().font_system
}

fn line(texts: &[&str]) -> Line {
    Line::new(
        0,
        texts
            .iter()
            .map(|text| Span::new(*text, Ink::Full))
            .collect(),
    )
}

fn run(line: &Line) -> Run<'_> {
    Run {
        line,
        left: 0.0,
        top: 0.0,
        clip: [0.0, 64.0],
        size: TextSize::Regular,
    }
}

fn keep(shelf: &mut Shelf, font_system: &mut FontSystem, lines: &[Line]) {
    let runs: Vec<Run<'_>> = lines.iter().map(run).collect();
    shelf.keep_shaped(font_system, &runs, (TextSize::Regular, METRICS));
}

fn mark_what_is_shaped(shelf: &mut Shelf) {
    for shaped in shelf.shaped.values_mut() {
        shaped.buffer.set_redraw(false);
    }
}

fn was_marked(shelf: &Shelf, text: &str) -> bool {
    !shelf.shaped[text].buffer.redraw()
}

fn kept_texts(shelf: &Shelf) -> Vec<&str> {
    let mut texts: Vec<&str> = shelf.shaped.keys().map(String::as_str).collect();
    texts.sort_unstable();
    texts
}

fn assert_near(values: &[f32], expected: &[f32]) {
    assert_eq!(values.len(), expected.len(), "{values:?} for {expected:?}");
    for (value, wanted) in values.iter().zip(expected) {
        assert!(
            (value - wanted).abs() <= NEAR,
            "{values:?} for {expected:?}"
        );
    }
}

fn glyphs_of(buffer: &Buffer) -> Vec<LayoutGlyph> {
    buffer
        .layout_runs()
        .flat_map(|run| run.glyphs.iter().cloned())
        .collect()
}

fn lefts(shelf: &Shelf, shown: &Run<'_>) -> Vec<f32> {
    shelf
        .areas(shown, Palette::default(), RIGHT)
        .map(|area| area.left)
        .collect()
}

#[test]
fn keeps_the_shape_of_a_span_whose_heat_changes() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let hot = Line::new(0, vec![Span::new("Dot", Ink::Full).heated(200)]);
    let cooler = Line::new(0, vec![Span::new("Dot", Ink::Full).heated(100)]);

    keep(&mut shelf, &mut font_system, &[hot]);
    mark_what_is_shaped(&mut shelf);
    keep(&mut shelf, &mut font_system, &[cooler]);

    assert!(was_marked(&shelf, "Dot"));
}

#[test]
fn keeps_the_shapes_of_a_line_that_fades() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let full = line(&["Dot", " draws"]);
    let faded = full.clone().faded(0.5);

    keep(&mut shelf, &mut font_system, &[full]);
    mark_what_is_shaped(&mut shelf);
    keep(&mut shelf, &mut font_system, &[faded]);

    assert!(was_marked(&shelf, "Dot"));
    assert!(was_marked(&shelf, " draws"));
}

#[test]
fn keeps_the_shape_of_a_span_whose_ink_changes() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let live = Line::new(0, vec![Span::new("Dot", Ink::Live)]);

    keep(&mut shelf, &mut font_system, &[line(&["Dot"])]);
    mark_what_is_shaped(&mut shelf);
    keep(&mut shelf, &mut font_system, &[live]);

    assert!(was_marked(&shelf, "Dot"));
}

#[test]
fn shapes_a_span_whose_text_changes_and_keeps_the_others() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();

    keep(&mut shelf, &mut font_system, &[line(&["Dot", " draws"])]);
    mark_what_is_shaped(&mut shelf);
    keep(&mut shelf, &mut font_system, &[line(&["Dot", " drew"])]);

    assert_eq!(kept_texts(&shelf), [" drew", "Dot"]);
    assert!(was_marked(&shelf, "Dot"));
    assert!(!was_marked(&shelf, " drew"));
    assert!(shelf.unused.is_empty());
}

#[test]
fn forgets_the_spans_no_longer_shown() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();

    keep(
        &mut shelf,
        &mut font_system,
        &[line(&["Dot"]), line(&["Claude"])],
    );
    keep(
        &mut shelf,
        &mut font_system,
        &[line(&["Claude"]), line(&["Opus"])],
    );

    assert_eq!(kept_texts(&shelf), ["Claude", "Opus"]);
    assert!(shelf.unused.is_empty());
}

#[test]
fn keeps_what_it_shaped_while_the_text_size_stays() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let lines = [line(&["Claude"])];

    keep(&mut shelf, &mut font_system, &lines);
    mark_what_is_shaped(&mut shelf);
    keep(&mut shelf, &mut font_system, &lines);

    assert!(was_marked(&shelf, "Claude"));
    assert_eq!(shelf.metrics, Some(METRICS));
}

#[test]
fn shapes_everything_again_when_the_text_size_changes() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let lines = [line(&["Claude"])];
    let runs: Vec<Run<'_>> = lines.iter().map(run).collect();
    let larger = Metrics::new(26.0, 40.0);

    keep(&mut shelf, &mut font_system, &lines);
    mark_what_is_shaped(&mut shelf);
    shelf.keep_shaped(&mut font_system, &runs, (TextSize::Regular, larger));

    assert!(!was_marked(&shelf, "Claude"));
    assert_eq!(shelf.shaped["Claude"].buffer.metrics(), larger);
    assert_eq!(shelf.metrics, Some(larger));
}

#[test]
fn shapes_identical_spans_once() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();

    keep(
        &mut shelf,
        &mut font_system,
        &[line(&["_"]), line(&["_", "Dot", "_"]), line(&["Dot"])],
    );

    assert_eq!(kept_texts(&shelf), ["Dot", "_"]);
}

#[test]
fn shapes_no_empty_span() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();

    keep(
        &mut shelf,
        &mut font_system,
        &[line(&["", "Dot", ""]), line(&[])],
    );

    assert_eq!(kept_texts(&shelf), ["Dot"]);
}

#[test]
fn shapes_only_the_runs_of_its_size() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let regular = line(&["Dot"]);
    let small = line(&["Claude"]);
    let runs = [
        run(&regular),
        Run {
            size: TextSize::Small,
            ..run(&small)
        },
    ];

    shelf.keep_shaped(&mut font_system, &runs, (TextSize::Regular, METRICS));

    assert_eq!(kept_texts(&shelf), ["Dot"]);
}

#[test]
fn shapes_a_span_without_any_colour() {
    let mut font_system = font_system();

    let shaped = shape(&mut font_system, "Dot", METRICS);

    let colours: Vec<_> = glyphs_of(&shaped.buffer)
        .iter()
        .map(|glyph| glyph.color_opt)
        .collect();
    assert_eq!(colours, [None, None, None]);
}

#[test]
fn measures_what_it_shaped_by_the_advances_of_the_font() {
    let mut font_system = font_system();
    let mut width_of = |text: &str| shape(&mut font_system, text, METRICS).width;

    let widths = [
        width_of("→é…x"),
        width_of("ab "),
        width_of(" "),
        width_of("e\u{301}"),
        width_of("⠿"),
    ];

    assert_near(
        &widths,
        &[4.0, 3.0, 1.0, 1.0, 1.0].map(|cells| cells * ADVANCE),
    );
}

#[test]
fn draws_arrows_box_drawing_math_greek_and_the_replacement_character() {
    let mut font_system = font_system();
    let drawn = "→←↑↓✓✗≥≤≠±×÷├──└│┌┐┘█░λΣπ€…•�⌘";

    let shaped = shape(&mut font_system, drawn, METRICS);

    let glyphs: Vec<u16> = glyphs_of(&shaped.buffer)
        .iter()
        .map(|glyph| glyph.glyph_id)
        .collect();
    assert_eq!(glyphs.len(), drawn.chars().count());
    assert!(
        !glyphs.contains(&0),
        "a character fell back to the empty glyph"
    );
}

#[test]
fn a_character_the_font_lacks_falls_back_to_the_empty_glyph() {
    let mut font_system = font_system();

    let shaped = shape(&mut font_system, "⠿", METRICS);

    let glyphs: Vec<u16> = glyphs_of(&shaped.buffer)
        .iter()
        .map(|glyph| glyph.glyph_id)
        .collect();
    assert_eq!(glyphs, [0]);
}

#[test]
fn lays_each_span_after_the_cells_of_the_spans_before_it() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let shown = line(&["› ", "", "Dot", " draws"]);
    keep(&mut shelf, &mut font_system, slice::from_ref(&shown));
    let placed = Run {
        left: 10.0,
        ..run(&shown)
    };

    assert_near(
        &lefts(&shelf, &placed),
        &[10.0, 10.0 + 2.0 * ADVANCE, 10.0 + 5.0 * ADVANCE],
    );
}

#[test]
fn lays_a_span_after_a_combining_mark_where_the_font_left_off() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let shown = line(&["cafe\u{301}", "!"]);
    keep(&mut shelf, &mut font_system, slice::from_ref(&shown));

    assert_near(&lefts(&shelf, &run(&shown)), &[0.0, 4.0 * ADVANCE]);
}

#[test]
fn colours_each_span_with_its_ink_its_heat_and_the_fade_of_its_line() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let shown = Line::new(
        0,
        vec![
            Span::new("Dot", Ink::Secondary),
            Span::new(" live", Ink::Live).heated(120),
            Span::new(" hot", Ink::Full).heated(200),
        ],
    )
    .faded(0.6);
    keep(&mut shelf, &mut font_system, slice::from_ref(&shown));
    let palette = Palette {
        live: [0x12, 0x9e, 0x5b],
    };

    let colours: Vec<Color> = shelf
        .areas(&run(&shown), palette, RIGHT)
        .map(|area| area.default_color)
        .collect();

    let expected: Vec<Color> = shown
        .spans
        .iter()
        .map(|span| color(shown.rgb_of(span, &palette)))
        .collect();
    assert_eq!(colours, expected);
    assert_ne!(
        colours[1],
        color(shown.rgb_of(&shown.spans[1], &Palette::default()))
    );
}

#[test]
fn draws_each_span_at_the_top_of_its_run_cut_to_its_band() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let shown = line(&["Dot", " draws"]);
    keep(&mut shelf, &mut font_system, slice::from_ref(&shown));
    let placed = Run {
        top: 30.0,
        clip: [12.4, 50.6],
        ..run(&shown)
    };

    let areas: Vec<(f32, TextBounds, f32)> = shelf
        .areas(&placed, Palette::default(), RIGHT)
        .map(|area| (area.top, area.bounds, area.scale))
        .collect();

    let bounds = TextBounds {
        left: 0,
        top: 12,
        right: RIGHT,
        bottom: 51,
    };
    assert_eq!(areas, [(30.0, bounds, 1.0), (30.0, bounds, 1.0)]);
}

#[test]
fn draws_each_span_with_its_own_shape() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let shown = line(&["Dot", " draws"]);
    keep(&mut shelf, &mut font_system, slice::from_ref(&shown));

    let texts: Vec<&str> = shelf
        .areas(&run(&shown), Palette::default(), RIGHT)
        .map(|area| area.buffer.lines[0].text())
        .collect();

    assert_eq!(texts, ["Dot", " draws"]);
}

#[test]
fn draws_nothing_for_a_line_without_text() {
    let mut font_system = font_system();
    let mut shelf = Shelf::default();
    let empty = line(&["", ""]);
    keep(&mut shelf, &mut font_system, slice::from_ref(&empty));

    let areas = shelf.areas(&run(&empty), Palette::default(), RIGHT).count();

    assert_eq!(areas, 0);
}

#[test]
fn rounds_clip_edges_to_whole_pixels() {
    assert_eq!(pixel(12.4), 12);
    assert_eq!(pixel(12.6), 13);
    assert_eq!(pixel(-3.0), -3);
}
