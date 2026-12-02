mod row;
mod section;

use std::time::Instant;

use dot_api::{Text, Translator};
use dot_transcript::{Span, index};

use crate::canvas::TextSize;
use crate::skills::board::{Area, Board, side_of};
use crate::skills::view::pen::{Pen, truncated};
use crate::skills::view::text::{as_count, quiet, typed};
use crate::skills::view::{Facts, Look, Offer};
use crate::skills::{Held, SkillsPage};

use self::section::{draw_header, draw_square};

const HEAD_ABOVE: f32 = 4.0;
const FOOT_BELOW: f32 = 6.0;
const SEARCH: &str = "⌕  ";
const BETWEEN: &str = "   ";

impl SkillsPage {
    pub(super) fn draw_list(
        &self,
        pen: &mut Pen<'_>,
        (board, facts): (&Board<'_>, &Facts<'_>),
        (look, now): (&Look<'_, impl Translator>, Instant),
    ) {
        let translator = look.translator;
        let [left, right] = board.frame.list;
        let small = pen.layout.line_height_of(TextSize::Small);
        let head = board.frame.whole.top - pen.points(HEAD_ABOVE) + small / 2.0;
        let message = match facts.offer() {
            Offer::Read => None,
            other => Some(other.text()),
        };
        if let Some(message) = message {
            let room = index(f64::from((right - left) / pen.advance(TextSize::Small)));
            pen.write(
                [left, head],
                TextSize::Small,
                vec![quiet(truncated(&translator.translate(message), room))],
            );
            return;
        }
        pen.write(
            [left, head],
            TextSize::Small,
            self.head(board, facts, translator),
        );
        if self.scroll() > 0 {
            let above = vec![quiet(
                translator.count(Text::SkillsMoreAbove, as_count(self.scroll())),
            )];
            let width = pen.width_of(&above, TextSize::Small);
            pen.write([right - width, head], TextSize::Small, above);
        }
        for header in &board.headers {
            draw_header(pen, header, (board, facts), translator);
        }
        for row in &board.rows {
            let candidate = &board.candidates[row.item];
            self.draw_row(pen, row, candidate, (board, facts), now);
        }
        let below = board
            .candidates
            .len()
            .saturating_sub(self.scroll() + board.rows.len());
        if below > 0 {
            let foot = board.frame.whole.bottom() + pen.points(FOOT_BELOW) + small / 2.0;
            pen.write(
                [left, foot],
                TextSize::Small,
                vec![quiet(
                    translator.count(Text::SkillsMoreBelow, as_count(below)),
                )],
            );
        }
        if let (Some(drag), Some([x, y])) = (self.drag().filter(|drag| drag.moved), look.pointer)
            && let Held::Candidate(name) = &drag.held
            && let Some(candidate) = board
                .candidates
                .iter()
                .find(|candidate| &candidate.entry.name == name)
        {
            let side = side_of(candidate.entry.tokens, &board.column);
            let square = Area {
                left: x - side / 2.0,
                top: y - side / 2.0,
                width: side,
                height: side,
            };
            draw_square(pen, square, candidate, (facts, true));
        }
    }

    fn head(
        &self,
        board: &Board<'_>,
        facts: &Facts<'_>,
        translator: &impl Translator,
    ) -> Vec<Span> {
        if board.candidates.is_empty() && !self.filter().is_empty() {
            return vec![quiet(translator.translate(Text::SkillsNoMatch))];
        }
        if !self.filter().is_empty() {
            let offered = facts
                .skills
                .catalog()
                .map_or(0, |catalog| catalog.entries().len());
            return vec![
                typed(format!("{SEARCH}{}", self.filter())),
                quiet(format!("{BETWEEN}{} / {offered}", board.candidates.len())),
            ];
        }
        let drag = translator.translate(Text::SkillsDragIntoMap);
        let shrink = board.shrink.map(|factor| {
            let shown =
                format!("{factor:.1}").replace('.', &translator.translate(Text::DecimalSeparator));
            format!(" · {}", translator.with(Text::SkillsSquaresShrunk, &shown))
        });
        vec![quiet(format!("{drag}{}", shrink.unwrap_or_default()))]
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/skills/view/list/mod.rs"]
mod tests;
