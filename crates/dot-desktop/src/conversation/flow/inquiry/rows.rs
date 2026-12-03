use std::f64::consts::PI;
use std::time::{Duration, Instant};

use dot_api::{Text, Translator};

use crate::conversation::flow::inquiry::asked::Asked;
use crate::conversation::flow::inquiry::{Inquiry, Target};
use crate::conversation::stage::rows_in_sight;
use dot_transcript::{Ink, Line, Placed, Span, Style, TEXT_INDENT, opacity, truncated};

pub(super) const FRAME_INK: Ink = Ink::Receding;
pub(super) const HOT: u8 = u8::MAX;
pub(super) const BOX_PADDING: usize = 4;
const RULED: Style = Style {
    face: dot_transcript::Face::Regular,
    ground: false,
    struck: false,
    underlined: false,
    ruled: true,
};
const ARRIVAL: Duration = Duration::from_millis(300);
const ARRIVAL_EASING: i32 = 3;
const PULSE_HALF_PERIOD: Duration = Duration::from_millis(700);
const DIMMEST_PULSE: f64 = 0.5;
const RULE_GAPS: usize = 2;
const CARET: &str = "_";
const SIDE: &str = "│";
const RULE: &str = "─";
const ANSWERED_MARK: &str = "✓ ";
const ANSWER_GAP: &str = "  ";
const TAB_GAP: &str = "   ";
const CURRENT_TAB: &str = "●";
const ANSWERED_TAB: &str = "✓";
const WAITING_TAB: &str = "○";
const MISSING_SLOT: &str = "{}";
const LIST: &str = ", ";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) line: Line,
    pub(super) boxed: bool,
    pub(super) arriving: bool,
    pub(super) target: Option<Target>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Laid {
    pub(super) rows: Vec<Row>,
    pub(super) focus_row: usize,
    pub(super) caret: Option<usize>,
    pulse: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Words {
    pub(super) asked: String,
    pub(super) one_choice: String,
    pub(super) several_choices: String,
    pub(super) own: String,
    pub(super) next: String,
    pub(super) send: String,
    pub(super) pick_one: String,
    pub(super) recommended: String,
    pub(super) preview: String,
    pub(super) previews: String,
    keys_pick: String,
    keys_check: String,
    missing: String,
    quote_open: String,
    quote_close: String,
}

impl Words {
    pub(super) fn new(count: usize, translator: &impl Translator) -> Self {
        let text = |text| translator.translate(text).into_owned();
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        Self {
            asked: translator.count(Text::QuestionsAsked, count).into_owned(),
            one_choice: text(Text::QuestionOneChoice),
            several_choices: text(Text::QuestionSeveralChoices),
            own: text(Text::QuestionOwnWords),
            next: text(Text::QuestionNext),
            send: text(Text::QuestionSend),
            pick_one: text(Text::QuestionPickOne),
            recommended: text(Text::QuestionRecommended),
            preview: text(Text::QuestionPreview),
            previews: text(Text::QuestionPreviews),
            keys_pick: text(Text::QuestionKeysPick),
            keys_check: text(Text::QuestionKeysCheck),
            missing: translator
                .with(Text::QuestionsMissing, MISSING_SLOT)
                .into_owned(),
            quote_open: text(Text::QuoteOpen),
            quote_close: text(Text::QuoteClose),
        }
    }

    pub(super) fn answer_of(&self, asked: &Asked) -> String {
        let mut said: Vec<String> = asked
            .picked
            .iter()
            .filter_map(|&place| asked.choices.get(place))
            .map(|choice| choice.label.clone())
            .collect();
        if !asked.own.is_empty() {
            said.push(format!(
                "{}{}{}",
                self.quote_open, asked.own, self.quote_close
            ));
        }
        said.join(LIST)
    }
}

impl Inquiry {
    pub(super) fn lay_out(&mut self) {
        let full = self.full_columns();
        let mut laid = Laid::default();
        for (at, asked) in self.asked.iter().enumerate() {
            if at != self.focus.question && asked.is_answered() {
                laid.rows.push(self.answered_row(at, asked, full));
            }
        }
        if !laid.rows.is_empty() {
            laid.rows.push(Row::default());
        }
        laid.pulse = Some(laid.rows.len());
        laid.rows.push(plain(self.head(full)));
        laid.rows.push(boxed(self.tabs()));
        laid.rows.push(boxed(Line::default()));
        self.lay_body(&mut laid);
        laid.rows.push(boxed(Line::default()));
        laid.rows.push(plain(self.foot(full)));
        let inner = self.inner() + usize::from(TEXT_INDENT);
        for row in laid.rows.iter_mut().filter(|row| row.boxed) {
            let room = inner.saturating_sub(usize::from(row.line.indent));
            row.line = clipped(std::mem::take(&mut row.line), room);
        }
        self.laid = laid;
    }

    pub(super) fn full_columns(&self) -> usize {
        self.width.columns() + usize::from(TEXT_INDENT)
    }

    pub(super) fn inner(&self) -> usize {
        self.full_columns().saturating_sub(BOX_PADDING).max(1)
    }

    pub(crate) fn rows(&self) -> usize {
        self.laid.rows.len()
    }

    pub(crate) const fn focus_row(&self) -> usize {
        self.laid.focus_row
    }

    pub(crate) fn caret_cell(&self) -> Option<(usize, usize)> {
        let row = self.laid.caret?;
        let line = &self.laid.rows.get(row)?.line;
        let columns: usize = line.spans.iter().map(Span::columns).sum();
        Some((row, usize::from(line.indent) + columns))
    }

    pub(crate) fn is_arriving(&self, now: Instant) -> bool {
        let latest = self.shown_at.max(self.arrived_at);
        now.saturating_duration_since(latest) < ARRIVAL
    }

    pub(crate) fn lines(
        &self,
        top_of: impl Fn(usize) -> f32,
        (row, height, rise): (f32, f32, f32),
        (now, caret_lit): (Instant, bool),
    ) -> Vec<Placed> {
        let boxed_in = arrived(self.arrived_at, now);
        let shown_in = arrived(self.shown_at, now).min(boxed_in);
        let risen = |top: f32, share: f64| {
            let lowered = (1.0 - share) * f64::from(rise);
            (top + dot_transcript::to_f32(lowered)).round()
        };
        let last_column = u16::try_from(self.full_columns().saturating_sub(1)).unwrap_or(0);
        let mut placed = Vec::new();
        for at in rows_in_sight(self.laid.rows.len(), &top_of, row, height) {
            let shown = &self.laid.rows[at];
            let top = top_of(at);
            let box_top = if boxed_in < 1.0 {
                risen(top, boxed_in)
            } else {
                top
            };
            if shown.boxed {
                for column in [0, last_column] {
                    let side = Line::new(column, vec![framed(SIDE)]).faded(boxed_in);
                    placed.push(place(box_top, side));
                }
            }
            let mut line = shown.line.clone();
            if self.laid.pulse == Some(at)
                && let Some(mark) = line.spans.get_mut(1)
            {
                mark.heat = pulse(self.asked_at, now);
            }
            if caret_lit && self.laid.caret == Some(at) {
                line.spans.push(Span::new(CARET, Ink::Full).heated(HOT));
            }
            let share = if shown.arriving { shown_in } else { boxed_in };
            let (top, line) = if share < 1.0 {
                (risen(top, share), line.faded(share))
            } else {
                (top, line)
            };
            placed.push(place(top, line));
        }
        placed
    }

    fn answered_row(&self, at: usize, asked: &Asked, full: usize) -> Row {
        let header = asked.header.chars().count();
        let room = full.saturating_sub(header + BOX_PADDING);
        let answer = truncated(&self.words.answer_of(asked), room);
        let line = Line::new(
            0,
            vec![
                Span::new(ANSWERED_MARK, Ink::Full),
                Span::new(format!("{}{ANSWER_GAP}", asked.header), Ink::Secondary),
                Span::new(answer, Ink::Full),
            ],
        );
        Row {
            target: Some(Target::Question(at)),
            ..plain(line)
        }
    }

    fn head(&self, full: usize) -> Line {
        let count = self.asked.len();
        let place = format!("{} / {count} ", self.focus.question + 1);
        let label = vec![
            Span::new("?", Ink::Full).heated(HOT),
            Span::new(format!(" {}", self.words.asked), Ink::Full),
        ];
        rule("╭─ ", label, vec![framed(place), framed("─╮")], full)
    }

    fn foot(&self, full: usize) -> Line {
        let missing: Vec<&str> = self
            .asked
            .iter()
            .filter(|asked| !asked.is_answered())
            .map(|asked| asked.header.as_str())
            .collect();
        let label = if self.missing_shown && !missing.is_empty() {
            let named = self
                .words
                .missing
                .replacen(MISSING_SLOT, &missing.join(LIST), 1);
            Span::new(format!("{named} "), Ink::Full).heated(HOT)
        } else if self.current().several {
            Span::new(format!("{} ", self.words.keys_check), FRAME_INK)
        } else {
            Span::new(format!("{} ", self.words.keys_pick), FRAME_INK)
        };
        rule("╰─ ", vec![label], vec![framed("─╯")], full)
    }

    fn tabs(&self) -> Line {
        let mut spans = Vec::new();
        for (at, asked) in self.asked.iter().enumerate() {
            let gap = if at == 0 { "" } else { TAB_GAP };
            let (mark, ink, heat) = if at == self.focus.question {
                (CURRENT_TAB, Ink::Full, HOT)
            } else if asked.is_answered() {
                (ANSWERED_TAB, Ink::Secondary, 0)
            } else {
                (WAITING_TAB, FRAME_INK, 0)
            };
            spans.push(Span::new(gap, Ink::Full));
            spans.push(Span::new(format!("{mark} {}", asked.header), ink).heated(heat));
        }
        clipped(Line::new(TEXT_INDENT, spans), self.inner())
    }
}

pub(super) fn boxed(line: Line) -> Row {
    Row {
        line,
        boxed: true,
        arriving: false,
        target: None,
    }
}

pub(super) fn arriving(line: Line, target: Option<Target>) -> Row {
    Row {
        arriving: true,
        target,
        ..boxed(line)
    }
}

pub(super) fn framed(text: impl Into<String>) -> Span {
    Span::new(text, FRAME_INK).styled(RULED)
}

pub(super) fn clipped(mut line: Line, room: usize) -> Line {
    let mut left = room;
    for span in &mut line.spans {
        let columns = span.columns();
        if columns > left {
            span.text = span.text.chars().take(left).collect();
        }
        left = left.saturating_sub(columns);
    }
    line.spans.retain(|span| !span.text.is_empty());
    line
}

fn plain(line: Line) -> Row {
    Row {
        line,
        ..Row::default()
    }
}

fn rule(left: &str, label: Vec<Span>, right: Vec<Span>, width: usize) -> Line {
    let columns = |spans: &[Span]| spans.iter().map(Span::columns).sum::<usize>();
    let inner = width.saturating_sub(left.chars().count() + columns(&right) + RULE_GAPS);
    let label = clipped(Line::new(0, label), inner.saturating_sub(1)).spans;
    let dashes = inner.saturating_sub(columns(&label)).max(1);
    let mut spans = vec![framed(left)];
    spans.extend(label);
    spans.push(framed(format!(" {} ", RULE.repeat(dashes))));
    spans.extend(right);
    Line::new(0, spans)
}

fn place(top: f32, line: Line) -> Placed {
    Placed {
        top,
        line,
        clip: None,
    }
}

fn arrived(since: Instant, now: Instant) -> f64 {
    let progress = now.saturating_duration_since(since).as_secs_f64() / ARRIVAL.as_secs_f64();
    1.0 - (1.0 - progress.clamp(0.0, 1.0)).powi(ARRIVAL_EASING)
}

fn pulse(since: Instant, now: Instant) -> u8 {
    let elapsed = now.saturating_duration_since(since).as_secs_f64();
    let wave = f64::midpoint((elapsed / PULSE_HALF_PERIOD.as_secs_f64() * PI).sin(), 1.0);
    opacity(DIMMEST_PULSE + wave * (1.0 - DIMMEST_PULSE))
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/inquiry/rows.rs"]
pub(super) mod tests;
