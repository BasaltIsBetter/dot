use dot_transcript::{Ink, Line, Placed, Span, TEXT_INDENT, columns};

use crate::canvas::{Layout, Pane, Scene, TextSize};

const LINES: usize = 45;
const NARROWEST_LINE: usize = 80;
const LINE_WIDTHS: usize = 17;
const WIDTH_STEP: usize = 7;
const WARM_LINES: usize = 5;
const HEATS: [u8; 3] = [230, 160, 90];
const GREEN: [u8; 3] = [0x4a, 0xde, 0x80];
const WORDS: [&str; 24] = [
    "the",
    "reply",
    "arrives",
    "word",
    "by",
    "word,",
    "écrit",
    "→",
    "cargo",
    "test",
    "-p",
    "dot-desktop",
    "shaped",
    "buffer",
    "glyph",
    "│",
    "rangée",
    "keep_shaped(&runs)",
    "…",
    "line",
    "Claude",
    "λ",
    "column",
    "✓",
];
const PARTS: [[(Ink, usize); 4]; 4] = [
    [
        (Ink::Full, 38),
        (Ink::Secondary, 14),
        (Ink::Full, 20),
        (Ink::Receding, 0),
    ],
    [
        (Ink::Receding, 2),
        (Ink::Full, 46),
        (Ink::Rgb(GREEN), 3),
        (Ink::Secondary, 0),
    ],
    [
        (Ink::Faint, 5),
        (Ink::Full, 40),
        (Ink::Live, 12),
        (Ink::Secondary, 0),
    ],
    [
        (Ink::Full, 30),
        (Ink::Receding, 2),
        (Ink::Full, 30),
        (Ink::Secondary, 0),
    ],
];

#[derive(Clone, Copy)]
pub(super) enum Case {
    AsWritten,
    Upper,
}

pub(super) fn screen(case: Case) -> Vec<Line> {
    (0..LINES)
        .map(|row| {
            let width =
                NARROWEST_LINE + (row * WIDTH_STEP) % LINE_WIDTHS - usize::from(TEXT_INDENT);
            let mut word = row * WORDS.len() / LINES;
            let mut left = width;
            let spans = PARTS[row % PARTS.len()]
                .iter()
                .map(|&(ink, wanted)| {
                    let wanted = if wanted == 0 { left } else { wanted.min(left) };
                    left -= wanted;
                    Span::new(words(&mut word, wanted, case), ink)
                })
                .collect();
            Line::new(TEXT_INDENT, spans)
        })
        .collect()
}

fn words(word: &mut usize, wanted: usize, case: Case) -> String {
    let mut text = String::new();
    while columns(&text) < wanted {
        text.push_str(WORDS[*word % WORDS.len()]);
        text.push(' ');
        *word += 1;
    }
    let text: String = text.chars().take(wanted).collect();
    match case {
        Case::AsWritten => text,
        Case::Upper => text.to_uppercase(),
    }
}

pub(super) fn warmed(screen: &[Line], cooled: u8) -> Vec<Line> {
    let warm_from = screen.len() - WARM_LINES;
    let mut lines = screen.to_vec();
    for line in &mut lines[warm_from..] {
        let cold: Vec<char> = line
            .spans
            .pop()
            .map_or_default(|span| span.text.chars().collect());
        let piece = cold.len().div_ceil(HEATS.len()).max(1);
        for (characters, heat) in cold.chunks(piece).zip(HEATS) {
            let text: String = characters.iter().collect();
            line.spans
                .push(Span::new(text, Ink::Full).heated(heat - cooled));
        }
    }
    lines
}

pub(super) fn scene(lines: Vec<Line>, layout: Layout) -> Scene {
    let line_height = layout.line_height_of(TextSize::Regular);
    let mut top = 0.0;
    let lines = lines
        .into_iter()
        .map(|line| {
            let placed = Placed {
                top,
                line,
                clip: None,
            };
            top += line_height;
            placed
        })
        .collect();
    Scene {
        layout,
        panes: vec![Pane {
            left: layout.x(0),
            size: TextSize::Regular,
            top: 0.0,
            bottom: layout.height(),
            lines,
        }],
        ..Scene::default()
    }
}
