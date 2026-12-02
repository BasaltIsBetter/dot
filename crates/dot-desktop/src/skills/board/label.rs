use dot_transcript::index;

use crate::canvas::{Layout, TextSize};
use crate::fan::float;

const SIZES: [TextSize; 2] = [TextSize::Small, TextSize::Tiny];
const BREAKS: [char; 2] = ['-', ':'];
const AMOUNT_GAP: usize = 2;
const ROUNDING: f64 = 1e-3;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Label {
    pub(crate) size: TextSize,
    pub(crate) lines: Vec<String>,
    pub(crate) amount: Amount,
    pub(crate) height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Amount {
    Beside,
    Below,
    Hidden,
}

struct Candidate {
    size: TextSize,
    lines: Vec<String>,
    inline: bool,
    whole: bool,
}

pub(crate) fn fitted(
    name: &str,
    amount: &str,
    [width, height]: [f32; 2],
    layout: &Layout,
) -> Label {
    let candidates: Vec<Candidate> = SIZES
        .iter()
        .map(|&size| candidate(name, amount, width, (size, layout)))
        .collect();
    let line = |candidate: &Candidate| layout.line_height_of(candidate.size);
    let count = |candidate: &Candidate| candidate.lines.len() + usize::from(!candidate.inline);
    let fits = |candidate: &Candidate| float(count(candidate)) * line(candidate) <= height;
    let names_fit =
        |candidate: &Candidate| float(candidate.lines.len()) * line(candidate) <= height;
    let chosen = candidates
        .iter()
        .find(|candidate| candidate.whole && fits(candidate))
        .or_else(|| candidates.iter().find(|candidate| fits(candidate)))
        .or_else(|| {
            candidates
                .iter()
                .find(|candidate| candidate.whole && names_fit(candidate))
        })
        .or(candidates.last())
        .unwrap_or_else(|| unreachable!("there are always two sizes to try"));
    let with_amount = fits(chosen);
    let amount = match (with_amount, chosen.inline) {
        (false, _) => Amount::Hidden,
        (true, true) => Amount::Beside,
        (true, false) => Amount::Below,
    };
    let shown = if with_amount {
        count(chosen)
    } else {
        chosen.lines.len()
    };
    Label {
        size: chosen.size,
        lines: chosen.lines.clone(),
        amount,
        height: float(shown) * line(chosen),
    }
}

fn candidate(
    name: &str,
    amount: &str,
    width: f32,
    (size, layout): (TextSize, &Layout),
) -> Candidate {
    let capacity = index(f64::from(width / layout.advance_of(size)) + ROUNDING).max(1);
    let pieces = pieces(name);
    let lines = lines_of(&pieces, capacity);
    let first = lines.first().map_or(0, |line| line.chars().count());
    Candidate {
        size,
        inline: lines.len() == 1 && first + AMOUNT_GAP + amount.chars().count() <= capacity,
        whole: pieces.iter().all(|piece| piece.chars().count() <= capacity),
        lines,
    }
}

fn pieces(name: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    for (at, letter) in name.char_indices() {
        if BREAKS.contains(&letter) {
            let end = at + letter.len_utf8();
            pieces.push(&name[start..end]);
            start = end;
        }
    }
    if start < name.len() {
        pieces.push(&name[start..]);
    }
    pieces
}

fn lines_of(pieces: &[&str], capacity: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for piece in pieces {
        let letters: Vec<char> = piece.chars().collect();
        for chunk in letters.chunks(capacity) {
            let chunk: String = chunk.iter().collect();
            match lines.last_mut() {
                Some(line) if line.chars().count() + chunk.chars().count() <= capacity => {
                    line.push_str(&chunk);
                }
                _ => lines.push(chunk),
            }
        }
    }
    lines
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/board/label.rs"]
mod tests;
