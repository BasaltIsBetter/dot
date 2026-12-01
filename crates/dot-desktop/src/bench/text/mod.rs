mod screen;

use std::hint::black_box;

use dot_transcript::Line;
use glyphon::TextArea;
use winit::dpi::PhysicalSize;

use self::screen::{Case, scene, screen, warmed};
use crate::canvas::{Layout, Scene, Typesetter};

const WINDOW: PhysicalSize<u32> = PhysicalSize::new(2_000, 2_000);
const RETINA: f64 = 2.0;
const RIGHT: i32 = 2_000;
const COOLING: u8 = 8;
const FADED: [f64; 2] = [0.8, 0.7];

/// A screen of text kept shaped from one frame to the next, as the window keeps it, without a
/// GPU: two frames shown in turn.
pub struct TextBench {
    typesetter: Typesetter,
    frames: [Scene; 2],
    turn: usize,
}

impl TextBench {
    /// Builds a screen of 45 lines of 80 to 96 columns, four spans each, shown again unchanged
    /// at every frame.
    #[must_use]
    pub fn still() -> Self {
        let screen = screen(Case::AsWritten);
        Self::showing([screen.clone(), screen])
    }

    /// Builds the same screen fading, as a pane does for 300 to 450 ms: every line changes its
    /// opacity at every frame.
    #[must_use]
    pub fn fading() -> Self {
        let screen = screen(Case::AsWritten);
        let [first, second] = FADED.map(|share| {
            screen
                .iter()
                .map(|line| line.clone().faded(share))
                .collect()
        });
        Self::showing([first, second])
    }

    /// Builds the same screen while a reply streams in: the last five lines end with three
    /// warm pieces, which cool at every frame.
    #[must_use]
    pub fn streaming() -> Self {
        let screen = screen(Case::AsWritten);
        Self::showing([0, COOLING].map(|cooled| warmed(&screen, cooled)))
    }

    /// Builds two screens whose lines all differ, shown in turn: every line is new at every
    /// frame.
    #[must_use]
    pub fn changing() -> Self {
        Self::showing([screen(Case::AsWritten), screen(Case::Upper)])
    }

    fn showing(screens: [Vec<Line>; 2]) -> Self {
        let layout = Layout::reflowed(WINDOW, RETINA);
        Self {
            typesetter: Typesetter::new(),
            frames: screens.map(|lines| scene(lines, layout)),
            turn: 0,
        }
    }

    /// Keeps the next frame's text shaped, lays out its areas and places their glyphs as the
    /// GPU's text renderer does; returns how many glyphs it placed.
    pub fn frame(&mut self) -> usize {
        let scene = &self.frames[self.turn % self.frames.len()];
        self.turn += 1;
        let runs = scene.runs();
        let overlay = scene.overlay_runs();
        self.typesetter
            .keep_shaped(&[&runs, &overlay], &scene.layout);
        let (_, areas) = self.typesetter.areas(&runs, scene.palette, RIGHT);
        place(areas)
    }

    /// Lays out the areas of the frame shown last, without shaping anything, and places their
    /// glyphs; returns how many glyphs it placed.
    pub fn areas(&mut self) -> usize {
        let scene = &self.frames[(self.turn + 1) % self.frames.len()];
        let runs = scene.runs();
        let (_, areas) = self.typesetter.areas(&runs, scene.palette, RIGHT);
        place(areas)
    }
}

fn place<'a>(areas: impl Iterator<Item = TextArea<'a>>) -> usize {
    let mut placed = 0;
    for area in areas {
        for run in area.buffer.layout_runs() {
            for glyph in run.glyphs {
                black_box(glyph.physical((area.left, area.top), area.scale));
                placed += 1;
            }
        }
    }
    placed
}
