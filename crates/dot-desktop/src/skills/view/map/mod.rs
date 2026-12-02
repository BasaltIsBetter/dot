mod frame;
mod tile;

use std::time::Instant;

use dot_api::{Text, Translator};
use dot_transcript::{Ink, Span, index, opacity};

use crate::canvas::{Paint, TextSize};
use crate::skills::board::{BLOCK_GAP, Block, Board, Part};
use crate::skills::view::pen::{Pen, inset, truncated};
use crate::skills::view::text::{TITLE_GLYPH, readout, title, tokens};
use crate::skills::view::{Facts, Look};
use crate::skills::{Held, SkillsPage};

use self::frame::{draw_gauge, draw_legend, draw_tag};

pub(super) use self::tile::draw_sprite_in;

const SYSTEM_FILL: f64 = 0.16;
const DRAGGED: f64 = 0.25;
const TITLE_GAP: f32 = 44.0;
const TITLE_MIDDLE: f32 = 9.0;
const READOUT_GAP: f32 = 12.0;
const BLOCK_PADDING: [f32; 2] = [8.0, 5.0];
const LABEL_WIDEST: f32 = 56.0;
const LABEL_TALLEST: f32 = 36.0;
const TITLE_BETWEEN: &str = "   ";
const LAST_PROMPT_ROOM: usize = 28;
const UNKNOWN: &str = "–––";

impl SkillsPage {
    pub(super) fn draw_map(
        &self,
        pen: &mut Pen<'_>,
        (board, facts): (&Board<'_>, &Facts<'_>),
        (look, now): (&Look<'_, impl Translator>, Instant),
    ) {
        let frame = board.frame;
        let translator = look.translator;
        let middle = frame.whole.top - pen.points(TITLE_GAP) + pen.points(TITLE_MIDDLE);
        let named = format!("{TITLE_GLYPH} {}", translator.translate(Text::SkillsTitle));
        let width = pen.write(
            [frame.whole.left, middle],
            TextSize::Regular,
            vec![Span::new(named, Ink::Full)],
        );
        let between = pen.width_of(&[Span::new(TITLE_BETWEEN, Ink::Full)], TextSize::Small);
        let unit_left = frame.whole.left + width + between;
        pen.write(
            [unit_left, middle],
            TextSize::Small,
            title(facts, translator),
        );

        let dragging = self.drag().filter(|drag| drag.moved);
        let hovered = look
            .pointer
            .filter(|_| self.drag().is_none())
            .and_then(|at| board.block_at(at));
        for block in &board.blocks {
            let is_hovered = hovered.is_some_and(|hovered| hovered.area == block.area);
            let is_dragged = dragging.is_some_and(|drag| held_block(&drag.held, block, facts));
            let shown = if is_dragged { DRAGGED } else { 1.0 };
            self.draw_block(pen, block, (is_hovered, shown), (facts, look, now));
        }
        draw_gauge(pen, board, facts);

        let inside = look.pointer.is_some_and(|at| board.holds_in_map(at));
        let line = pen.layout.line_height_of(TextSize::Small);
        let below = frame.whole.bottom() + pen.points(READOUT_GAP) + line / 2.0;
        let spans = readout(facts, (hovered, self.drag(), inside), translator);
        pen.write([frame.whole.left, below], TextSize::Small, spans);
        draw_legend(pen, board, facts, translator);
        if let (Some(drag), Some(at)) = (dragging, look.pointer) {
            draw_tag(pen, &drag.held, at, translator);
        }
    }

    fn draw_block(
        &self,
        pen: &mut Pen<'_>,
        block: &Block,
        (hovered, shown): (bool, f64),
        (facts, look, now): (&Facts<'_>, &Look<'_, impl Translator>, Instant),
    ) {
        let area = inset(block.area, pen.points(BLOCK_GAP / 2.0));
        match block.part {
            Part::System => pen.ground(area, Paint::shaded(Ink::Full, 0, opacity(SYSTEM_FILL))),
            Part::Conversation => pen.ground(area, Paint::ink(Ink::Ground)),
            Part::Skill(index) => {
                let name = facts.skills.loaded().get(index).map_or("", String::as_str);
                self.draw_tile(
                    pen,
                    (area, block.tokens, name),
                    (hovered, shown),
                    (facts, now),
                );
                return;
            }
        }
        if hovered {
            pen.outline(area, pen.points(1.0), Paint::ink(Ink::Full));
        }
        let fits =
            area.width >= pen.points(LABEL_WIDEST) && area.height >= pen.points(LABEL_TALLEST);
        if !fits {
            return;
        }
        let ink = if hovered { Ink::Full } else { Ink::Secondary };
        let [across, down] = BLOCK_PADDING.map(|value| pen.points(value));
        let room = index(f64::from(
            (area.width - 2.0 * across) / pen.advance(TextSize::Small),
        ));
        let line = pen.layout.line_height_of(TextSize::Small);
        let mut middle = area.top + down + line / 2.0;
        let lines = match block.part {
            Part::System => vec![
                vec![Span::new(
                    look.translator.translate(Text::SkillsSystem),
                    ink,
                )],
                vec![Span::new(known(block.tokens, facts), ink)],
            ],
            _ => conversation_lines(facts, (block.tokens, room, ink), look.translator),
        };
        for spans in lines {
            if middle + line / 2.0 > area.bottom() {
                break;
            }
            pen.write_faded([area.left + across, middle], TextSize::Small, spans, shown);
            middle += line;
        }
    }
}

fn conversation_lines(
    facts: &Facts<'_>,
    (cost, room, ink): (u64, usize, Ink),
    translator: &impl Translator,
) -> Vec<Vec<Span>> {
    let conversation = translator.translate(Text::SkillsConversation);
    let exchanges = translator.count(Text::SkillsExchanges, facts.exchanges);
    let opening: Vec<&str> = facts.last_prompt.split_whitespace().collect();
    let opening = truncated(&opening.join(" "), LAST_PROMPT_ROOM);
    let last = translator.with(Text::SkillsLastPrompt, &opening);
    let head = truncated(&format!("{conversation} · {exchanges}"), room);
    vec![
        vec![Span::new(head, ink)],
        vec![Span::new(truncated(&last, room), Ink::Receding)],
        vec![Span::new(tokens(cost), ink)],
    ]
}

fn known(count: u64, facts: &Facts<'_>) -> String {
    if facts.context.used == 0 {
        UNKNOWN.to_owned()
    } else {
        tokens(count)
    }
}

fn held_block(held: &Held, block: &Block, facts: &Facts<'_>) -> bool {
    match (held, block.part) {
        (Held::Conversation, Part::Conversation) => true,
        (Held::Loaded(name), Part::Skill(index)) => facts.skills.loaded().get(index) == Some(name),
        _ => false,
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/skills/view/map/mod.rs"]
mod tests;
