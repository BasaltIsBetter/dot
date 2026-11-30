use winit::dpi::PhysicalSize;

use super::*;
use crate::canvas::layout::TextSize;
use crate::canvas::mark::Paint;
use dot_transcript::{Ink, Span};

const WINDOW: PhysicalSize<u32> = PhysicalSize::new(2880, 1800);

fn layout() -> Layout {
    Layout::zoomed(WINDOW, 2.0)
}

fn line(indent: u16, text: &str) -> Line {
    Line::new(indent, vec![Span::new(text, Ink::Full)])
}

#[test]
fn an_empty_scene_has_no_text_to_draw() {
    assert_eq!(Scene::default().runs(), Vec::new());
}

#[test]
fn places_grid_lines_on_their_rows_across_the_whole_window() {
    let layout = layout();
    let scene = Scene {
        lines: vec![line(3, "title"), Line::default(), line(0, "hint")],
        layout,
        ..Scene::default()
    };

    let runs = scene.runs();

    assert_eq!(
        runs,
        vec![
            Run {
                line: &scene.lines[0],
                left: layout.x(3),
                top: layout.line_top(0),
                clip: [0.0, 1_800.0],
                size: TextSize::Regular,
            },
            Run {
                line: &scene.lines[2],
                left: layout.x(0),
                top: layout.line_top(2),
                clip: [0.0, 1_800.0],
                size: TextSize::Regular,
            },
        ]
    );
}

#[test]
fn places_pane_lines_where_they_were_put_from_the_pane_left_and_clipped_to_the_pane() {
    let layout = layout();
    let scene = Scene {
        panes: vec![Pane {
            left: layout.x(0) + 24.0,
            size: TextSize::Regular,
            top: 100.0,
            bottom: 300.0,
            lines: vec![Placed {
                top: 80.0,
                line: line(2, "cut at the top"),
                clip: None,
            }],
        }],
        layout,
        ..Scene::default()
    };

    let runs = scene.runs();

    assert_eq!(
        runs,
        vec![Run {
            line: &scene.panes[0].lines[0].line,
            left: layout.x(2) + 24.0,
            top: 80.0,
            clip: [100.0, 300.0],
            size: TextSize::Regular,
        }]
    );
}

#[test]
fn draws_the_strip_text_last_on_its_own_grid() {
    let layout = layout();
    let scene = Scene {
        lines: vec![line(0, "above")],
        strip: Some(Strip {
            text: line(4, "Opus 5.5"),
            ..Strip::default()
        }),
        layout,
        ..Scene::default()
    };

    let runs = scene.runs();

    assert_eq!(runs.len(), 2);
    assert_eq!(runs[1].left, layout.strip_x(4));
    assert_eq!(runs[1].top, layout.strip_text_top());
    assert_eq!(runs[1].size, TextSize::Small);
}

#[test]
fn places_the_columns_of_a_small_pane_with_the_small_advance() {
    let layout = layout();
    let scene = Scene {
        panes: vec![Pane {
            left: 50.0,
            size: TextSize::Small,
            top: 0.0,
            bottom: 300.0,
            lines: vec![Placed {
                top: 10.0,
                line: line(4, "glyph"),
                clip: Some([5.0, 400.0]),
            }],
        }],
        layout,
        ..Scene::default()
    };

    let runs = scene.runs();

    assert_eq!(
        runs[0].left,
        50.0 + 4.0 * layout.advance_of(TextSize::Small)
    );
    assert_eq!(runs[0].size, TextSize::Small);
    assert_eq!(runs[0].clip, [5.0, 300.0]);
}

#[test]
fn fades_and_draws_everything_closer_to_a_point() {
    let white = Paint::ink(Ink::Full);
    let mut scene = Scene {
        panes: vec![Pane {
            left: 300.0,
            size: TextSize::Regular,
            top: 0.0,
            bottom: 1_000.0,
            lines: vec![Placed {
                top: 500.0,
                line: line(0, "text"),
                clip: None,
            }],
        }],
        marks: vec![Rectangle {
            left: 300.0,
            top: 500.0,
            width: 10.0,
            height: 10.0,
            color: white,
        }],
        layout: layout(),
        ..Scene::default()
    };

    scene.fade_around([100.0, 100.0], 51, 0.5);

    assert_eq!(scene.panes[0].left, 200.0);
    assert_eq!(scene.panes[0].lines[0].top, 300.0);
    assert_eq!(scene.panes[0].lines[0].line.alpha, 51);
    assert_eq!((scene.marks[0].left, scene.marks[0].top), (200.0, 300.0));
    assert_eq!(scene.marks[0].color, white.dimmed(51));
}

#[test]
fn leaves_out_a_line_faded_to_nothing() {
    let scene = Scene {
        lines: vec![line(0, "gone").faded(0.0)],
        layout: layout(),
        ..Scene::default()
    };

    assert_eq!(scene.runs(), Vec::new());
}

fn placed_at(top: f32, text: &str) -> Placed {
    Placed {
        top,
        line: line(0, text),
        clip: None,
    }
}

#[test]
fn draws_only_the_lines_that_reach_into_their_pane_or_the_window() {
    let layout = layout();
    let height = layout.line_height_of(TextSize::Regular);
    let scene = Scene {
        panes: vec![Pane {
            left: 0.0,
            size: TextSize::Regular,
            top: 100.0,
            bottom: 300.0,
            lines: vec![
                placed_at(100.0 - height - 1.0, "above"),
                placed_at(100.0 - height, "touching the top"),
                placed_at(200.0, "inside"),
                placed_at(300.0, "touching the bottom"),
                placed_at(301.0, "below"),
            ],
        }],
        layout,
        ..Scene::default()
    };

    let shown: Vec<String> = scene
        .runs()
        .iter()
        .map(|run| run.line.spans[0].text.clone())
        .collect();

    assert_eq!(shown, ["touching the top", "inside", "touching the bottom"]);
}

#[test]
fn draws_no_line_past_the_bottom_of_the_window() {
    let layout = layout();
    let scene = Scene {
        panes: vec![Pane {
            left: 0.0,
            size: TextSize::Regular,
            top: 0.0,
            bottom: 10_000.0,
            lines: vec![
                placed_at(1_000.0, "in the window"),
                placed_at(1_801.0, "past it"),
            ],
        }],
        layout,
        ..Scene::default()
    };

    let shown: Vec<String> = scene
        .runs()
        .iter()
        .map(|run| run.line.spans[0].text.clone())
        .collect();

    assert_eq!(shown, ["in the window"]);
}

fn written(text: &str) -> Scene {
    Scene {
        lines: vec![line(0, text)],
        strip: Some(Strip {
            text: line(4, "Opus 5.5"),
            ..Strip::default()
        }),
        panes: vec![Pane {
            left: 10.0,
            size: TextSize::Small,
            top: 0.0,
            bottom: 100.0,
            lines: vec![placed_at(20.0, "pane")],
        }],
        layout: layout(),
        ..Scene::default()
    }
}

#[test]
fn has_the_same_text_when_only_its_shapes_change() {
    let before = written("hello");
    let mut moved = written("hello");
    moved.marks.push(Rectangle {
        left: 1.0,
        top: 2.0,
        width: 3.0,
        height: 4.0,
        color: Paint::ink(Ink::Full),
    });
    moved.veils.push(Rectangle {
        left: 0.0,
        top: 0.0,
        width: 10.0,
        height: 10.0,
        color: Paint::ink(Ink::Full),
    });
    moved.animating = true;

    assert!(before.has_the_text_of(&moved));
}

#[test]
fn has_other_text_when_a_line_a_pane_the_strip_the_palette_or_the_layout_changes() {
    let before = written("hello");
    let mut changes: Vec<Scene> = Vec::new();
    changes.push(written("hello!"));
    let mut pane = written("hello");
    pane.panes[0].lines[0].top = 21.0;
    changes.push(pane);
    let mut strip = written("hello");
    strip.strip.as_mut().unwrap().text = line(4, "Opus 5");
    changes.push(strip);
    let mut palette = written("hello");
    palette.palette.live = [1, 2, 3];
    changes.push(palette);
    let mut laid_out = written("hello");
    laid_out.layout = Layout::zoomed(PhysicalSize::new(1000, 700), 2.0);
    changes.push(laid_out);
    let mut gone = written("hello");
    gone.strip = None;
    changes.push(gone);

    for (index, changed) in changes.iter().enumerate() {
        assert!(!before.has_the_text_of(changed), "change {index}");
    }
}
