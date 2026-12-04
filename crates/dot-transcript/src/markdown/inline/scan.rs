use std::ops::Range;

use crate::markdown::inline::link::{Brackets, Link};
use crate::markdown::inline::run::{Run, counts_as_run, is_delimiter, may_grow_into_a_run};

const BACKTICK: char = '`';
const BACKSLASH: char = '\\';
const OPEN_BRACKET: char = '[';

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Token {
    Text(Range<usize>),
    Run {
        index: usize,
        start: usize,
    },
    Code {
        content: Range<usize>,
        closed: bool,
    },
    Link {
        text: Range<usize>,
        address: Range<usize>,
    },
    Withheld,
}

#[derive(Debug, Default)]
pub(super) struct Scanned {
    pub(super) tokens: Vec<Token>,
    pub(super) runs: Vec<Run>,
    pub(super) unsettled: bool,
}

pub(super) struct Scanner<'a> {
    raw: &'a str,
    open: bool,
    in_link: bool,
    scanned: Scanned,
    text_start: usize,
    lonely_backticks: Vec<usize>,
    brackets: Brackets,
}

impl<'a> Scanner<'a> {
    pub(super) fn new(raw: &'a str, open: bool, in_link: bool) -> Self {
        Self {
            raw,
            open,
            in_link,
            scanned: Scanned::default(),
            text_start: 0,
            lonely_backticks: Vec::new(),
            brackets: Brackets::default(),
        }
    }

    pub(super) fn scan(mut self, before: Option<char>) -> Scanned {
        let raw = self.raw;
        let mut index = 0;
        while let Some(character) = raw[index..].chars().next() {
            let next = match character {
                BACKSLASH => self.escape(index),
                BACKTICK => self.code(index),
                OPEN_BRACKET if !self.in_link => self.link(index),
                delimiter if is_delimiter(delimiter) => self.run(index, delimiter, before),
                other => Some(index + other.len_utf8()),
            };
            let Some(next) = next else {
                self.scanned.tokens.push(Token::Withheld);
                self.scanned.unsettled = true;
                return self.scanned;
            };
            index = next;
        }
        self.flush(raw.len());
        self.scanned
    }

    fn flush(&mut self, end: usize) {
        if self.text_start < end {
            let text = self.text_start..end;
            self.scanned.tokens.push(Token::Text(text));
        }
    }

    fn token(&mut self, at: usize, token: Token, end: usize) -> usize {
        self.flush(at);
        self.scanned.tokens.push(token);
        self.text_start = end;
        end
    }

    fn escape(&mut self, index: usize) -> Option<usize> {
        match self.raw[index + 1..].chars().next() {
            None if self.open => {
                self.flush(index);
                None
            }
            Some(escaped) if escaped.is_ascii_punctuation() => {
                self.flush(index);
                self.text_start = index + 1;
                Some(index + 1 + escaped.len_utf8())
            }
            _ => Some(index + 1),
        }
    }

    fn code(&mut self, index: usize) -> Option<usize> {
        let length = run_length(self.raw, index, BACKTICK);
        let after = index + length;
        if self.open && after == self.raw.len() {
            self.flush(index);
            return None;
        }
        let close = if self.lonely_backticks.contains(&length) {
            None
        } else {
            closing_backticks(self.raw, after, length)
        };
        let Some(close) = close else {
            if !self.open {
                self.lonely_backticks.push(length);
                return Some(after);
            }
            let content = after..self.raw.len();
            self.scanned.unsettled = true;
            let code = Token::Code {
                content,
                closed: false,
            };
            return Some(self.token(index, code, self.raw.len()));
        };
        let end = close + length;
        self.scanned.unsettled |= self.open && end == self.raw.len();
        let code = Token::Code {
            content: after..close,
            closed: true,
        };
        Some(self.token(index, code, end))
    }

    fn link(&mut self, index: usize) -> Option<usize> {
        match self.brackets.link_at(self.raw, index, self.open) {
            Link::Found { text, address, end } => {
                Some(self.token(index, Token::Link { text, address }, end))
            }
            Link::Waiting => {
                self.flush(index);
                None
            }
            Link::Not => Some(index + 1),
        }
    }

    fn run(&mut self, index: usize, delimiter: char, before: Option<char>) -> Option<usize> {
        let length = run_length(self.raw, index, delimiter);
        let after = index + length;
        if self.open && after == self.raw.len() && may_grow_into_a_run(delimiter, length) {
            self.flush(index);
            return None;
        }
        if !counts_as_run(delimiter, length) {
            return Some(after);
        }
        let previous = self.raw[..index].chars().next_back().or(before);
        let next = self.raw[after..].chars().next();
        let at_end = self.open && next.is_none();
        self.scanned.unsettled |= at_end;
        let run = Run::new(delimiter, length, [previous, next], at_end);
        let token = Token::Run {
            index: self.scanned.runs.len(),
            start: index,
        };
        self.scanned.runs.push(run);
        Some(self.token(index, token, after))
    }
}

fn run_length(raw: &str, start: usize, character: char) -> usize {
    raw[start..]
        .bytes()
        .take_while(|&byte| char::from(byte) == character)
        .count()
}

fn closing_backticks(raw: &str, from: usize, length: usize) -> Option<usize> {
    let mut index = from;
    while let Some(found) = raw[index..].find(BACKTICK) {
        let start = index + found;
        let found_length = run_length(raw, start, BACKTICK);
        if found_length == length {
            return Some(start);
        }
        index = start + found_length;
    }
    None
}

#[cfg(test)]
#[path = "../../../../../tests/dot-transcript/markdown/inline/scan.rs"]
mod tests;
