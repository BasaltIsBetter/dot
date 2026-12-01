use glyphon::cosmic_text::CacheKey;
use glyphon::{Attrs, Buffer, Family, Shaping};
use proptest::prelude::*;
use winit::dpi::PhysicalSize;

use super::*;
use crate::canvas::layout::Fit;
use crate::canvas::scene::{Pane, Scene};
use dot_transcript::{Ink, Line, Placed, Span};

const FRAME: PhysicalSize<u32> = PhysicalSize::new(256, 64);
const RESOLUTION: Resolution = Resolution {
    width: 256,
    height: 64,
};
const WINDOW: PhysicalSize<u32> = PhysicalSize::new(2_000, 1_400);
const RIGHT: i32 = 2_000;
const PANE_LEFT: f32 = 37.0;
const PANE_STEP: f32 = 600.0;
const FITS: [(f64, f32); 5] = [(1.0, 1.0), (2.0, 0.8), (2.0, 0.9), (2.0, 1.0), (2.0, 1.3)];
const NEAR: f32 = 0.005;
const SHOWN: &str = "[a-zA-Z0-9 →é…│λ✓漢⠿_(){}\u{301}]{0,12}";

type Drawn = (u16, f32, f32);
type Pixel = (CacheKey, i32, i32);

fn gpu() -> (wgpu::Device, wgpu::Queue) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .expect("drawing tests need a Metal GPU");
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap()
}

fn layout_of((retina, size): (f64, f32)) -> Layout {
    Layout::fitted(
        WINDOW,
        retina,
        Fit {
            size,
            ..Fit::default()
        },
    )
}

fn scene_of(lines: &[Line], layout: Layout) -> Scene {
    let panes = SIZES
        .iter()
        .zip([0.0, 1.0, 2.0])
        .map(|(&size, pane)| {
            let line_height = layout.line_height_of(size);
            let lines = lines
                .iter()
                .zip([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
                .map(|(line, row)| Placed {
                    top: row * line_height,
                    line: line.clone(),
                    clip: None,
                })
                .collect();
            Pane {
                left: PANE_LEFT + pane * PANE_STEP,
                size,
                top: 0.0,
                bottom: layout.height(),
                lines,
            }
        })
        .collect();
    Scene {
        layout,
        panes,
        ..Scene::default()
    }
}

fn whole_line(font_system: &mut FontSystem, line: &Line, metrics: Metrics) -> Buffer {
    let font = Attrs::new().family(Family::Name("JetBrains Mono"));
    let mut buffer = Buffer::new_empty(metrics);
    let spans = line
        .spans
        .iter()
        .map(|span| (span.text.as_str(), font.clone()));
    buffer.set_rich_text(spans, &font, Shaping::Basic, None);
    buffer.shape_until_scroll(font_system, false);
    buffer
}

fn drawn(buffer: &Buffer, left: f32, top: f32) -> Vec<(Drawn, Pixel)> {
    buffer
        .layout_runs()
        .flat_map(|layout_run| {
            let line_y = layout_run.line_y;
            layout_run.glyphs.iter().map(move |glyph| {
                let physical = glyph.physical((left, top), 1.0);
                (
                    (glyph.glyph_id, left + glyph.x, top + line_y),
                    (physical.cache_key, physical.x, physical.y),
                )
            })
        })
        .collect()
}

fn drawn_by_whole_lines(
    typesetter: &mut Typesetter,
    runs: &[Run<'_>],
    layout: &Layout,
) -> Vec<(Drawn, Pixel)> {
    runs.iter()
        .flat_map(|run| {
            let metrics = Metrics::new(
                layout.font_size_of(run.size),
                layout.line_height_of(run.size),
            );
            let buffer = whole_line(&mut typesetter.font_system, run.line, metrics);
            drawn(&buffer, run.left, run.top)
        })
        .collect()
}

fn drawn_by_spans(
    typesetter: &mut Typesetter,
    runs: &[Run<'_>],
    layout: &Layout,
) -> Vec<(Drawn, Pixel)> {
    typesetter.keep_shaped(&[runs], layout);
    let (_, areas) = typesetter.areas(runs, Palette::default(), RIGHT);
    areas
        .flat_map(|area| drawn(area.buffer, area.left, area.top))
        .collect()
}

fn both_ways(lines: &[Line], fit: (f64, f32)) -> [Vec<(Drawn, Pixel)>; 2] {
    let mut typesetter = Typesetter::new();
    let layout = layout_of(fit);
    let scene = scene_of(lines, layout);
    let runs = scene.runs();
    [
        drawn_by_whole_lines(&mut typesetter, &runs, &layout),
        drawn_by_spans(&mut typesetter, &runs, &layout),
    ]
}

fn farthest_apart(whole: &[(Drawn, Pixel)], spans: &[(Drawn, Pixel)]) -> f32 {
    assert_eq!(whole.len(), spans.len(), "not the same glyphs");
    whole
        .iter()
        .zip(spans)
        .map(
            |(((whole_glyph, whole_x, whole_y), _), ((glyph, x, y), _))| {
                assert_eq!(whole_glyph, glyph, "not the same glyphs");
                assert_eq!(whole_y, y, "not on the same baseline");
                (whole_x - x).abs()
            },
        )
        .fold(0.0, f32::max)
}

fn pixels(drawn: &[(Drawn, Pixel)]) -> Vec<Pixel> {
    drawn.iter().map(|(_, pixel)| *pixel).collect()
}

fn shown_lines() -> Vec<Line> {
    vec![
        Line::new(
            2,
            vec![
                Span::new("Dot draws ", Ink::Full),
                Span::new("every", Ink::Live).heated(200),
                Span::new(" span", Ink::Secondary),
            ],
        ),
        Line::new(
            7,
            vec![
                Span::new("→ é … │ λ ✓ ", Ink::Full),
                Span::new("", Ink::Full),
                Span::new("漢⠿ x", Ink::Receding),
            ],
        ),
        Line::new(
            0,
            vec![
                Span::new("word ".repeat(19), Ink::Full),
                Span::new("ending", Ink::Faint),
            ],
        ),
        Line::new(
            2,
            vec![
                Span::new("cafe\u{301} ", Ink::Full),
                Span::new("na\u{308}ive", Ink::Live).heated(90),
                Span::new(" \u{301}x", Ink::Secondary),
            ],
        ),
        Line::new(
            2,
            (0..32)
                .map(|index| {
                    let ink = if index % 2 == 0 {
                        Ink::Full
                    } else {
                        Ink::Secondary
                    };
                    Span::new(format!("{index:>2} "), ink)
                })
                .collect(),
        ),
    ]
}

#[test]
fn places_each_glyph_where_the_whole_line_put_it() {
    for fit in FITS {
        let [whole, spans] = both_ways(&shown_lines(), fit);

        assert!(farthest_apart(&whole, &spans) <= NEAR, "{fit:?}");
    }
}

#[test]
fn draws_each_glyph_on_the_pixels_the_whole_line_drew_it_at_every_size() {
    for fit in FITS {
        let [whole, spans] = both_ways(&shown_lines(), fit);

        assert_eq!(pixels(&whole), pixels(&spans), "{fit:?}");
    }
}

#[test]
fn places_a_very_long_line_where_the_whole_line_put_it() {
    let lines = [Line::new(
        0,
        vec![
            Span::new("x".repeat(400), Ink::Full),
            Span::new("y", Ink::Secondary),
        ],
    )];

    for fit in FITS {
        let [whole, spans] = both_ways(&lines, fit);

        assert!(farthest_apart(&whole, &spans) <= NEAR, "{fit:?}");
    }
}

proptest! {
    #[test]
    fn places_any_text_where_the_whole_line_put_it(
        texts in prop::collection::vec(SHOWN, 0..8),
        indent in 0_u16..12,
        fit in prop::sample::select(FITS.to_vec()),
    ) {
        let spans = texts.into_iter().map(|text| Span::new(text, Ink::Full)).collect();
        let [whole, spans] = both_ways(&[Line::new(indent, spans)], fit);

        prop_assert!(farthest_apart(&whole, &spans) <= NEAR);
    }
}

#[test]
fn shapes_a_line_of_each_size_at_that_size() {
    let mut typesetter = Typesetter::new();
    let layout = layout_of(FITS[3]);
    let scene = scene_of(&[Line::new(0, vec![Span::new("Dot", Ink::Full)])], layout);
    let runs = scene.runs();

    typesetter.keep_shaped(&[&runs], &layout);
    let (_, areas) = typesetter.areas(&runs, Palette::default(), RIGHT);
    let metrics: Vec<Metrics> = areas.map(|area| area.buffer.metrics()).collect();

    let expected: Vec<Metrics> = SIZES
        .iter()
        .map(|&size| Metrics::new(layout.font_size_of(size), layout.line_height_of(size)))
        .collect();
    assert_eq!(metrics, expected);
}

#[test]
fn prepares_every_span_it_shows_for_the_gpu() {
    let (device, queue) = gpu();
    let mut text = TextLayer::new(&device, &queue, wgpu::TextureFormat::Bgra8Unorm);
    let layout = Layout::zoomed(FRAME, 1.0);
    let lines = [
        Line::new(
            0,
            vec![
                Span::new("Dot", Ink::Full),
                Span::new(" draws", Ink::Live).heated(120),
            ],
        ),
        Line::new(0, vec![Span::new("Claude", Ink::Secondary)]),
    ];
    let runs: Vec<Run<'_>> = lines
        .iter()
        .map(|line| Run {
            line,
            left: 0.0,
            top: 0.0,
            clip: [0.0, 64.0],
            size: TextSize::Regular,
        })
        .collect();

    text.prepare(
        &device,
        &queue,
        (&runs, &[]),
        (&layout, Palette::default()),
        RESOLUTION,
    )
    .unwrap();

    let (_, areas) = text.typesetter.areas(&runs, Palette::default(), RIGHT);
    let shown: Vec<(&str, Metrics)> = areas
        .map(|area| (area.buffer.lines[0].text(), area.buffer.metrics()))
        .collect();
    let metrics = Metrics::new(layout.font_size(), layout.line_height());
    assert_eq!(
        shown,
        [("Dot", metrics), (" draws", metrics), ("Claude", metrics)]
    );
}

#[test]
fn loads_a_regular_a_bold_and_a_slanted_face() {
    let typesetter = Typesetter::new();

    assert_eq!(typesetter.font_system.db().faces().count(), FONTS.len());
}
