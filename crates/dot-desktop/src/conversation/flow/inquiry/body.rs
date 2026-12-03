use std::ops::Range;

use crate::conversation::flow::inquiry::asked::{Asked, Offered};
use crate::conversation::flow::inquiry::rows::{
    FRAME_INK, HOT, Laid, arriving, boxed, clipped, framed,
};
use crate::conversation::flow::inquiry::{Inquiry, KEYS, Target};
use crate::conversation::stage::within_columns;
use dot_transcript::{Ink, Line, Span, Style, TEXT_INDENT, columns, wrap};

const NUMBER_END: &str = ". ";
const TITLE_GAP: &str = "  ";
const KIND_MARK: &str = "  · ";
const DETAILS_INDENT: u16 = 2;
const PREVIEW_INDENT: u16 = 2;
const PREVIEW_SEPARATOR: &str = " · ";
const MOST_TEXT_ROWS: usize = 10;
const MOST_DETAIL_ROWS: usize = 12;
const MOST_LABEL_ROWS: usize = 4;
const MOST_HINT_ROWS: usize = 4;
const POINTER: &str = "▸ ";
const NO_POINTER: &str = "  ";
const SINGLE_MARKS: [&str; 2] = ["○", "◉"];
const SEVERAL_MARKS: [&str; 2] = ["□", "■"];
const LEAD: u16 = 7;
const HINT_GAP: &str = "  ";
const TAG_GAP: &str = "  ";
const OWN_MARK: &str = "   ✎ ";
const OWN_ROOM_LESS: usize = 10;
const NEXT_LEAD: &str = "   ";
const MISSING_CHOICE_GAP: &str = "  ";
const RECOMMENDED_HEAT: u8 = 217;
const NEXT_HEAT: u8 = 153;
const WRITING_HEAT: u8 = 128;
const SHADES: [char; 2] = ['░', '█'];
const BOX_DRAWING: std::ops::RangeInclusive<char> = '\u{2500}'..='\u{257f}';

impl Inquiry {
    pub(super) fn lay_body(&self, laid: &mut Laid) {
        let asked = self.current();
        for line in self.title(asked) {
            laid.rows.push(arriving(line, None));
        }
        laid.rows.push(arriving(Line::default(), None));
        for line in self.details(asked) {
            laid.rows.push(arriving(line, None));
        }
        for option in 0..asked.options() {
            if asked.is_next(option) {
                laid.rows.push(boxed(Line::default()));
            }
            let first = laid.rows.len();
            for line in self.option_lines(asked, option) {
                laid.rows.push(arriving(line, Some(Target::Option(option))));
            }
            if option == self.focus.option {
                let last = laid.rows.len().saturating_sub(1);
                let writing = asked.is_own(option);
                laid.focus_row = if writing { last } else { first };
                laid.caret = (writing && !asked.own.is_empty()).then_some(last);
            }
        }
        for line in self.preview_lines(asked) {
            laid.rows.push(arriving(line, None));
        }
    }

    fn details(&self, asked: &Asked) -> Vec<Line> {
        if asked.details.is_empty() {
            return Vec::new();
        }
        let room = self
            .inner()
            .saturating_sub(usize::from(DETAILS_INDENT))
            .max(1);
        let mut lines: Vec<Line> = wrap(&asked.details, room)
            .into_iter()
            .take(MOST_DETAIL_ROWS)
            .map(|range| {
                let shown = within_columns(asked.details[range].trim_end(), room);
                Line::new(
                    TEXT_INDENT + DETAILS_INDENT,
                    vec![Span::new(shown, Ink::Secondary)],
                )
            })
            .collect();
        lines.push(Line::default());
        lines
    }

    fn title(&self, asked: &Asked) -> Vec<Line> {
        let number = format!("{}{NUMBER_END}", self.focus.question + 1);
        let kind = if asked.several {
            &self.words.several_choices
        } else {
            &self.words.one_choice
        };
        let header_end = asked.header.len();
        let (header, text_start) = if asked.header.is_empty() {
            (String::new(), 0)
        } else {
            (
                format!("{}{TITLE_GAP}", asked.header),
                header_end + TITLE_GAP.len(),
            )
        };
        let whole = format!("{header}{}{KIND_MARK}{kind}", asked.text);
        let kind_start = text_start + asked.text.len();
        let lead = columns(&number);
        let room = self.inner().saturating_sub(lead).max(1);
        let hang = TEXT_INDENT + u16::try_from(lead).unwrap_or(0);
        wrap(&whole, room)
            .into_iter()
            .take(MOST_TEXT_ROWS)
            .enumerate()
            .map(|(index, range)| {
                let mut spans = split(&whole, range, [header_end, kind_start]);
                if index == 0 {
                    spans.insert(0, Span::new(number.clone(), FRAME_INK));
                    return clipped(Line::new(TEXT_INDENT, spans), self.inner());
                }
                clipped(Line::new(hang, spans), room)
            })
            .collect()
    }

    fn option_lines(&self, asked: &Asked, option: usize) -> Vec<Line> {
        let focused = option == self.focus.option;
        let pointer = if focused {
            Span::new(POINTER, Ink::Full).heated(HOT)
        } else {
            Span::new(NO_POINTER, Ink::Full)
        };
        if asked.is_own(option) {
            return self.own_lines(asked, pointer, focused);
        }
        if asked.is_next(option) {
            return vec![self.next_line(asked, pointer, focused)];
        }
        let Some(choice) = asked.choices.get(option) else {
            return Vec::new();
        };
        let chosen = asked.picked.contains(&option);
        let [off, on] = if asked.several {
            SEVERAL_MARKS
        } else {
            SINGLE_MARKS
        };
        let mark = if chosen {
            Span::new(on, Ink::Full).heated(HOT)
        } else {
            Span::new(off, FRAME_INK)
        };
        let key = KEYS.chars().nth(option).unwrap_or(' ');
        let lead = vec![pointer, mark, Span::new(format!(" {key}  "), FRAME_INK)];
        self.choice_lines(choice, &lead, chosen || focused, focused)
    }

    fn choice_lines(&self, choice: &Offered, lead: &[Span], lit: bool, focused: bool) -> Vec<Line> {
        let room = self.inner().saturating_sub(usize::from(LEAD)).max(1);
        let hang = TEXT_INDENT + LEAD;
        let ink = if lit || choice.recommended {
            Ink::Full
        } else {
            Ink::Secondary
        };
        let style = Style {
            underlined: focused,
            ..Style::default()
        };
        let mut lines: Vec<Line> = wrap(&choice.label, room)
            .into_iter()
            .take(MOST_LABEL_ROWS)
            .map(|range| {
                let shown = within_columns(choice.label[range].trim_end(), room);
                Span::new(shown, ink).styled(style)
            })
            .enumerate()
            .map(|(index, label)| match index {
                0 => {
                    let mut spans = lead.to_vec();
                    spans.push(label);
                    Line::new(TEXT_INDENT, spans)
                }
                _ => Line::new(hang, vec![label]),
            })
            .collect();
        let last_label = lines
            .last()
            .and_then(|line| line.spans.last())
            .map_or(0, Span::columns);
        let mut used = last_label;
        if choice.recommended {
            let tag = format!("{TAG_GAP}{}", self.words.recommended);
            let tag_columns = columns(&tag);
            if last_label + tag_columns <= room
                && let Some(line) = lines.last_mut()
            {
                line.spans
                    .push(Span::new(tag, Ink::Full).heated(RECOMMENDED_HEAT));
                used = last_label + tag_columns;
            } else {
                let tag = Span::new(self.words.recommended.clone(), Ink::Full);
                used = tag.columns();
                lines.push(Line::new(hang, vec![tag.heated(RECOMMENDED_HEAT)]));
            }
        }
        if choice.hint.is_empty() {
            return lines;
        }
        let gap = columns(HINT_GAP);
        if used + gap + columns(&choice.hint) <= room
            && let Some(line) = lines.last_mut()
        {
            let hint = format!("{HINT_GAP}{}", choice.hint);
            line.spans.push(Span::new(hint, FRAME_INK));
            return lines;
        }
        let hints = wrap(&choice.hint, room).into_iter().take(MOST_HINT_ROWS);
        lines.extend(hints.map(|range| {
            let shown = within_columns(choice.hint[range].trim_end(), room);
            Line::new(hang, vec![Span::new(shown, FRAME_INK)])
        }));
        lines
    }

    fn own_lines(&self, asked: &Asked, pointer: Span, focused: bool) -> Vec<Line> {
        if asked.own.is_empty() {
            let ink = if focused { Ink::Secondary } else { FRAME_INK };
            let placeholder = format!("{OWN_MARK}{}", self.words.own);
            return vec![Line::new(
                TEXT_INDENT,
                vec![pointer, Span::new(placeholder, ink)],
            )];
        }
        let heat = if focused { WRITING_HEAT } else { 0 };
        let room = self.inner().saturating_sub(OWN_ROOM_LESS).max(1);
        let hang =
            TEXT_INDENT + u16::try_from(columns(NO_POINTER) + columns(OWN_MARK)).unwrap_or(0);
        let mut pointer = Some(pointer);
        wrap(&asked.own, room)
            .into_iter()
            .map(|range| {
                let row = Span::new(&asked.own[range], Ink::Full).heated(heat);
                match pointer.take() {
                    Some(pointer) => {
                        let mark = Span::new(OWN_MARK, Ink::Full).heated(heat);
                        Line::new(TEXT_INDENT, vec![pointer, mark, row])
                    }
                    None => Line::new(hang, vec![row]),
                }
            })
            .collect()
    }

    fn next_line(&self, asked: &Asked, pointer: Span, focused: bool) -> Line {
        let current = self.focus.question;
        let last = self
            .asked
            .iter()
            .enumerate()
            .all(|(at, other)| at == current || other.is_answered());
        let word = if last {
            &self.words.send
        } else {
            &self.words.next
        };
        let ready = asked.is_answered();
        let button = format!("{NEXT_LEAD}{word}");
        let mut spans = vec![pointer];
        if ready {
            let heat = if focused { HOT } else { NEXT_HEAT };
            spans.push(Span::new(button, Ink::Full).heated(heat));
        } else {
            spans.push(Span::new(button, FRAME_INK));
            let why = format!("{MISSING_CHOICE_GAP}{}", self.words.pick_one);
            spans.push(Span::new(why, FRAME_INK));
        }
        clipped(Line::new(TEXT_INDENT, spans), self.inner())
    }

    fn preview_lines(&self, asked: &Asked) -> Vec<Line> {
        let indent = TEXT_INDENT + PREVIEW_INDENT;
        let room = self.inner().saturating_sub(usize::from(PREVIEW_INDENT));
        let focused = asked.choices.get(self.focus.option);
        if let Some(choice) = focused.filter(|choice| !choice.preview.is_empty()) {
            let named = format!("{}{PREVIEW_SEPARATOR}{}", self.words.preview, choice.label);
            let mut lines = vec![
                Line::default(),
                clipped(Line::new(indent, vec![Span::new(named, FRAME_INK)]), room),
            ];
            lines.extend(
                choice
                    .preview
                    .iter()
                    .map(|line| clipped(Line::new(indent, sketched(line)), room)),
            );
            return lines;
        }
        if !asked.has_previews() {
            return Vec::new();
        }
        let hint = Span::new(self.words.previews.clone(), FRAME_INK);
        vec![
            Line::default(),
            clipped(Line::new(indent, vec![hint]), room),
        ]
    }
}

fn split(whole: &str, range: Range<usize>, [header_end, kind_start]: [usize; 2]) -> Vec<Span> {
    let range = range.start..whole[range.clone()].trim_end().len() + range.start;
    let mut spans = Vec::new();
    let mut from = range.start;
    for (until, ink, heat) in [
        (header_end, Ink::Full, HOT),
        (kind_start, Ink::Full, 0),
        (range.end, FRAME_INK, 0),
    ] {
        let until = until.clamp(from, range.end);
        if until > from {
            spans.push(Span::new(&whole[from..until], ink).heated(heat));
        }
        from = until;
    }
    spans
}

fn sketched(line: &str) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    let mut run = String::new();
    let mut drawn = false;
    for character in line.chars() {
        let is_drawing = BOX_DRAWING.contains(&character) || SHADES.contains(&character);
        if is_drawing != drawn && !run.is_empty() {
            spans.push(sketch_span(std::mem::take(&mut run), drawn));
        }
        drawn = is_drawing;
        run.push(character);
    }
    if !run.is_empty() {
        spans.push(sketch_span(run, drawn));
    }
    spans
}

fn sketch_span(text: String, drawn: bool) -> Span {
    if drawn {
        framed(text)
    } else {
        Span::new(text, Ink::Secondary)
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/inquiry/body.rs"]
mod tests;
