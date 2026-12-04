use std::ops::Range;
use std::time::Instant;

use crate::ink::Ink;
use crate::line::{Line, Placed, Span, TEXT_INDENT};
use crate::motion::SETTLE;
use crate::transcript::entry::{Entry, FOOTNOTE_HANG};
use crate::transcript::fade::heat;
use crate::transcript::view::place::{Motion, Place};
use crate::transcript::view::row::indent_at;

pub(super) const FOOTNOTE_MARK: &str = "*";
const MARK_AND_SPACE: &str = "* ";
pub(super) const MARK_INK: Ink = Ink::Rgb([0x5c, 0x5c, 0x5c]);
const LABEL_INK: Ink = Ink::Receding;
const ANSWER_INK: Ink = Ink::Rgb([0x9e, 0x9e, 0x9e]);

pub(super) fn push_footnote_row(
    placed: &mut Vec<Placed>,
    (entry, row): (&Entry, usize),
    (place, top): (Place, f32),
    alpha: f64,
    now: Instant,
) {
    let Some(footnote) = entry.footnote_answers() else {
        return;
    };
    let range = entry.shown_row(row);
    let spans = spans_of(entry, range.clone(), footnote.labels());
    let line = if row == 0 {
        let mut marked = vec![Span::new(MARK_AND_SPACE, MARK_INK)];
        marked.extend(spans);
        Line::new(TEXT_INDENT, marked)
    } else {
        Line::new(indent_at(FOOTNOTE_HANG), spans)
    }
    .faded(alpha);
    let rise = footnote
        .holding(range.start)
        .and_then(|answered| SETTLE.eased(now.saturating_duration_since(answered.at)));
    placed.push(match rise {
        Some(eased) => place.moving(top, Motion::Rising(eased), line),
        None => Placed {
            top,
            line,
            clip: None,
        },
    });
}

pub(super) fn mark_of(footnoted: Instant, now: Instant) -> Span {
    Span::new(FOOTNOTE_MARK, MARK_INK).heated(heat(now.saturating_duration_since(footnoted)))
}

fn spans_of(
    entry: &Entry,
    row: Range<usize>,
    labels: impl Iterator<Item = Range<usize>>,
) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut push = |bytes: Range<usize>, ink: Ink| {
        if !bytes.is_empty() {
            spans.push(Span::new(&entry.text[bytes], ink));
        }
    };
    let mut at = row.start;
    for label in labels.filter(|label| label.end > row.start && label.start < row.end) {
        let start = label.start.max(row.start);
        let end = label.end.min(row.end);
        push(at..start, ANSWER_INK);
        push(start..end, LABEL_INK);
        at = end;
    }
    push(at..row.end, ANSWER_INK);
    spans
}

#[cfg(test)]
#[path = "../../../../../tests/dot-transcript/transcript/view/footnote.rs"]
mod tests;
