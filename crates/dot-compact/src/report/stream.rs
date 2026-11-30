use std::borrow::Cow;

use dot_api::Toggle;

use crate::command::CommandLine;
use crate::noise::{self, Cleaned};
use crate::note::NEW_LINE;
use crate::report::progress::{active, shortened};
use crate::report::rules::Rule;
use crate::shape::{self, Hunk};

const LONGEST_WAIT: usize = 64 * 1_024;
const CARRIAGE_RETURN: char = '\r';
const LINE_ENDINGS: [char; 2] = [NEW_LINE, CARRIAGE_RETURN];

/// What shortens the output of a command while the command still runs.
///
/// Lines are told as soon as they cannot change any more. When the terminal is cleaned, they
/// lose its colours, and a line the program redraws in place, such as a progress bar, is told
/// once, as it was drawn last; [`LineStream::drawn_over_note`] then says how many characters
/// were drawn over. A line whose start was already told, at a pause, cannot be taken back: when
/// the program redraws it, its next state is told on a line of its own. The lines of a hunk of
/// a diff only lose their colours. When progress is counted, a run of progress lines of a tool
/// the command names waits for the line that ends it, or for [`LineStream::rest`], and becomes
/// a count in square brackets. No more than 64 KiB ever waits: past that, the run is told as it
/// stands, and the line that has not ended stays waiting unless it is the one that went past
/// 64 KiB.
pub struct LineStream {
    cleaning: bool,
    rules: Vec<&'static Rule>,
    open: String,
    waiting: String,
    drawn_over: usize,
    open_hunk: Option<Hunk>,
    told: Told,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Told {
    AtALineStart,
    MidLine { after_a_return: bool },
    BeforeARedrawing,
}

impl LineStream {
    pub(crate) fn of(command: &CommandLine<'_>, cleaning: Toggle, counting: Toggle) -> Self {
        Self {
            cleaning: cleaning.is_on(),
            rules: if counting.is_on() {
                active(command)
            } else {
                Vec::new()
            },
            open: String::new(),
            waiting: String::new(),
            drawn_over: 0,
            open_hunk: None,
            told: Told::AtALineStart,
        }
    }

    /// Takes the next piece of the output and returns what can be told now.
    pub fn push(&mut self, piece: &str) -> String {
        let earlier = self.waiting.len();
        self.waiting.push_str(piece);
        let last_break = piece.rfind(NEW_LINE);
        if let Told::MidLine { after_a_return } = self.told
            && self.cleaning
            && self.open_hunk.is_none()
        {
            self.look_for_a_redraw(piece, after_a_return);
        }
        let complete = match last_break {
            Some(end) => {
                let unfinished = self.waiting.split_off(earlier + end + NEW_LINE.len_utf8());
                std::mem::replace(&mut self.waiting, unfinished)
            }
            None => String::new(),
        };

        let clean = if self.cleaning {
            self.cleaned(&complete)
        } else {
            Cow::Borrowed(complete.as_str())
        };
        if self.cleaning && self.open_hunk.is_none() {
            self.forget_what_was_drawn_over(if last_break.is_some() { 0 } else { earlier });
        }
        let fresh: Vec<&str> = clean.lines().collect();
        let settled = (0..fresh.len())
            .rev()
            .find(|&at| !self.rules.iter().any(|rule| rule.drops(&fresh, at)))
            .map_or(0, |last_kept| last_kept + 1);
        let still_open = &fresh[settled..];
        let kept_open = if settled == 0 { self.open.len() } else { 0 };
        let open_length = kept_open + length_of(still_open);

        if open_length + self.waiting.len() > LONGEST_WAIT {
            let mut at_once = self.lines_told(&fresh);
            if self.waiting.len() > LONGEST_WAIT {
                at_once.push_str(&std::mem::take(&mut self.waiting));
            }
            return self.tell(at_once);
        }
        let said = if settled == 0 {
            String::new()
        } else {
            self.lines_told(&fresh[..settled])
        };
        for line in still_open {
            self.open.push_str(line);
            self.open.push(NEW_LINE);
        }
        self.tell(said)
    }

    /// Returns what was still waiting, when the output pauses or ends.
    pub fn rest(&mut self) -> String {
        let unfinished = std::mem::take(&mut self.waiting);
        let said = self.lines_told(&[]);
        self.tell(format!("{said}{unfinished}"))
    }

    /// Returns, once, how many characters the lines redrawn in place drew over since it was last
    /// asked, as a note such as `[+120 chars drawn over by carriage returns]`; `None` when
    /// nothing was drawn over.
    pub fn drawn_over_note(&mut self) -> Option<String> {
        noise::drawn_over_note(std::mem::take(&mut self.drawn_over))
    }

    /// Returns whether what it told last stops in the middle of a line.
    #[must_use]
    pub const fn ends_mid_line(&self) -> bool {
        !matches!(self.told, Told::AtALineStart)
    }

    fn cleaned<'a>(&mut self, complete: &'a str) -> Cow<'a, str> {
        if self.open_hunk.is_none() && !shape::may_hold_a_hunk(complete) {
            let Cleaned { text, drawn_over } = noise::clean(complete);
            self.drawn_over += drawn_over;
            return text;
        }
        let mut cleaned = String::with_capacity(complete.len());
        for line in complete.split_inclusive(NEW_LINE) {
            let without_colours = noise::without_colours(line);
            let ended = without_colours.trim_end_matches(LINE_ENDINGS);
            if let Some(hunk) = self.open_hunk.take()
                && let Some(left) = hunk.after(ended)
            {
                self.open_hunk = (!left.is_read()).then_some(left);
                cleaned.push_str(&without_colours);
                continue;
            }
            let Cleaned { text, drawn_over } = noise::clean(line);
            self.drawn_over += drawn_over;
            self.open_hunk = Hunk::opened_by(&text);
            cleaned.push_str(&text);
        }
        Cow::Owned(cleaned)
    }

    fn lines_told(&mut self, fresh: &[&str]) -> String {
        let open = std::mem::take(&mut self.open);
        let lines: Vec<&str> = open.lines().chain(fresh.iter().copied()).collect();
        told(&self.rules, &lines)
    }

    fn tell(&mut self, mut told: String) -> String {
        if told.is_empty() {
            return told;
        }
        if self.told == Told::BeforeARedrawing {
            told.insert(0, NEW_LINE);
        }
        self.told = if told.ends_with(NEW_LINE) {
            Told::AtALineStart
        } else {
            Told::MidLine {
                after_a_return: told.ends_with(CARRIAGE_RETURN),
            }
        };
        told
    }

    fn look_for_a_redraw(&mut self, piece: &str, after_a_return: bool) {
        let (line, ends) = match piece.split_once(NEW_LINE) {
            Some((line, _)) => (line, true),
            None => (piece, false),
        };
        self.told = if noise::redraws(line, after_a_return) {
            Told::BeforeARedrawing
        } else if ends {
            Told::AtALineStart
        } else if line.is_empty() {
            self.told
        } else {
            Told::MidLine {
                after_a_return: line.ends_with(CARRIAGE_RETURN),
            }
        };
    }

    fn forget_what_was_drawn_over(&mut self, earlier: usize) {
        let (old, new) = self.waiting.split_at(earlier);
        let drawn_over = noise::drawn_over_after(old, new);
        if drawn_over == 0 {
            return;
        }
        self.drawn_over += noise::visible_length(&self.waiting[..drawn_over]);
        self.waiting.replace_range(..drawn_over, "");
    }
}

fn length_of(lines: &[&str]) -> usize {
    lines
        .iter()
        .map(|line| line.len() + NEW_LINE.len_utf8())
        .sum()
}

fn told(rules: &[&Rule], lines: &[&str]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    shortened(rules, lines).0
}

#[cfg(test)]
#[path = "../../../../tests/dot-compact/report/stream.rs"]
mod tests;
