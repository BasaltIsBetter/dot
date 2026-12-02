use std::time::Instant;

use dot_transcript::{Ink, OPAQUE, Span, index, opacity};

use crate::canvas::{Icon, Paint, TextSize};
use crate::skills::SkillsPage;
use crate::skills::board::{Area, Board, Candidate, Row, SQUARE, STAR_ZONE};
use crate::skills::stock::{Entry, FAVORITES_COLOR};
use crate::skills::view::Facts;
use crate::skills::view::list::section::{color_of, draw_square};
use crate::skills::view::pen::{Pen, solid, truncated};
use crate::skills::view::text::{own_name, tokens};

const TEXT_GAP: f32 = 12.0;
const DOT: f32 = 7.0;
const DOT_GAP: f32 = 7.0;
const SELECTED_SHIFT: f32 = 9.0;
const STAR_DOT: f32 = 2.5;
const COST_GAP: &str = "  ";
pub(super) const STAR: &str = "★ ";

impl SkillsPage {
    pub(super) fn draw_row(
        &self,
        pen: &mut Pen<'_>,
        row: &Row,
        candidate: &Candidate<'_>,
        (board, facts): (&Board<'_>, &Facts<'_>),
        now: Instant,
    ) {
        let selected = row.item == self.index();
        let [left, right] = board.frame.list;
        let square = Area {
            left,
            top: row.top,
            width: row.height,
            height: row.height,
        };
        draw_square(pen, square, candidate, (facts, selected));

        let color = color_of(candidate, facts);
        let text_left = left + pen.points(SQUARE + TEXT_GAP);
        let shift = if selected {
            pen.points(SELECTED_SHIFT)
        } else {
            0.0
        };
        let middle = row.top + row.height / 2.0 - shift;
        let dot = pen.points(DOT);
        pen.mark(
            Area {
                left: text_left,
                top: (middle - dot / 2.0).round(),
                width: dot,
                height: dot,
            },
            solid(color),
        );

        let entry = candidate.entry;
        let cost = vec![Span::new(
            format!("{COST_GAP}{}", tokens(entry.tokens)),
            if selected { Ink::Secondary } else { Ink::Faint },
        )];
        let name_left = text_left + dot + pen.points(DOT_GAP);
        let name_right = right - pen.points(STAR_ZONE) - pen.width_of(&cost, TextSize::Small);
        let room = index(f64::from(
            (name_right - name_left) / pen.advance(TextSize::Regular),
        ));
        let ink = if selected { Ink::Full } else { Ink::Receding };
        let mut spans = if self.filter().is_empty() {
            vec![Span::new(own_name(entry), ink)]
        } else {
            marked(entry, &candidate.hits, ink)
        };
        trim_to(&mut spans, room);
        let width = pen.write([name_left, middle], TextSize::Regular, spans);
        pen.write([name_left + width, middle], TextSize::Small, cost);
        self.draw_star(pen, (&entry.name, selected), [right, middle], (facts, now));

        if selected {
            let family = entry
                .family
                .and_then(|family| facts.skills.catalog()?.families().get(family).cloned())
                .unwrap_or_default();
            let about = if family.is_empty() {
                entry.about.clone()
            } else {
                format!("{family} · {}", entry.about)
            };
            let room = index(f64::from(
                (right - text_left) / pen.advance(TextSize::Small),
            ));
            let about_middle = middle + 2.0 * pen.points(SELECTED_SHIFT);
            pen.write(
                [text_left, about_middle],
                TextSize::Small,
                vec![Span::new(truncated(&about, room), Ink::Receding)],
            );
        }
    }

    fn draw_star(
        &self,
        pen: &mut Pen<'_>,
        (name, selected): (&str, bool),
        [right, middle]: [f32; 2],
        (facts, now): (&Facts<'_>, Instant),
    ) {
        let favorite = facts.favorites.iter().any(|favorite| favorite == name);
        let (icon, ink) = star_look(favorite, selected);
        let heat = opacity(self.star_of(name, now));
        let paint = Paint::shaded(ink, heat, OPAQUE).dimmed(opacity(pen.shown));
        let dot = pen.points(STAR_DOT).round().max(1.0);
        let [width, height] = [Icon::width(), Icon::height()].map(|cells| cells * dot);
        let corner = [(right - width).round(), (middle - height / 2.0).round()];
        pen.marks.extend(icon.drawn(corner, dot, paint));
    }
}

fn star_look(favorite: bool, selected: bool) -> (Icon, Ink) {
    if favorite {
        return (Icon::Star, Ink::Rgb(FAVORITES_COLOR));
    }
    let ink = if selected { Ink::Full } else { Ink::Receding };
    (Icon::HollowStar, ink)
}

fn marked(entry: &Entry, hits: &[usize], ink: Ink) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    for (index, letter) in own_name(entry).chars().enumerate() {
        let wanted = if hits.contains(&(entry.shared + index)) {
            Ink::Live
        } else {
            ink
        };
        match spans.last_mut() {
            Some(span) if span.ink == wanted => span.text.push(letter),
            _ => spans.push(Span::new(letter.to_string(), wanted)),
        }
    }
    spans
}

fn trim_to(spans: &mut Vec<Span>, room: usize) {
    let total: usize = spans.iter().map(|span| span.text.chars().count()).sum();
    if total <= room {
        return;
    }
    let mut left = room.saturating_sub(1);
    let mut kept = Vec::new();
    for mut span in spans.drain(..) {
        let count = span.text.chars().count();
        if count <= left {
            left -= count;
            kept.push(span);
            continue;
        }
        span.text = span.text.chars().take(left).collect();
        span.text.push('…');
        kept.push(span);
        break;
    }
    *spans = kept;
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/skills/view/list/row.rs"]
mod tests;
