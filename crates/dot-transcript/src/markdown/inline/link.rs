use std::ops::Range;

const BACKSLASH: char = '\\';
const CLOSE_BRACKET: char = ']';
const OPEN_PARENTHESIS: char = '(';
const CLOSE_PARENTHESIS: char = ')';
pub(super) const LONGEST_LINK: usize = 2_048;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Link {
    Found {
        text: Range<usize>,
        address: Range<usize>,
        end: usize,
    },
    Waiting,
    Not,
}

#[derive(Debug, Default)]
pub(super) struct Brackets {
    known: Option<(usize, Option<usize>)>,
}

impl Brackets {
    pub(super) fn link_at(&mut self, raw: &str, start: usize, open: bool) -> Link {
        let waiting = || {
            if open && raw.len() - start <= LONGEST_LINK {
                Link::Waiting
            } else {
                Link::Not
            }
        };
        let close = self.closing(raw, start);
        let Some(close) = close.filter(|&close| close - start <= LONGEST_LINK) else {
            return waiting();
        };
        match raw[close + 1..].chars().next() {
            None => return waiting(),
            Some(OPEN_PARENTHESIS) => {}
            Some(_) => return Link::Not,
        }
        let address_start = close + 2;
        let mut depth = 0_usize;
        for (offset, character) in raw[address_start..].char_indices() {
            let at = address_start + offset;
            if at - start > LONGEST_LINK || character.is_whitespace() {
                return Link::Not;
            }
            match character {
                CLOSE_PARENTHESIS if depth == 0 => {
                    return Link::Found {
                        text: start + 1..close,
                        address: address_start..at,
                        end: at + 1,
                    };
                }
                OPEN_PARENTHESIS => depth += 1,
                CLOSE_PARENTHESIS => depth -= 1,
                _ => {}
            }
        }
        waiting()
    }

    fn closing(&mut self, raw: &str, start: usize) -> Option<usize> {
        let from = start + 1;
        if let Some((known_from, found)) = self.known
            && known_from <= from
            && found.is_none_or(|close| close >= from)
        {
            return found;
        }
        let found = first_unescaped(raw, from, CLOSE_BRACKET);
        self.known = Some((from, found));
        found
    }
}

fn first_unescaped(raw: &str, from: usize, wanted: char) -> Option<usize> {
    let mut index = from;
    while let Some(found) = raw[index..].find(wanted) {
        let at = index + found;
        let backslashes = raw[..at]
            .bytes()
            .rev()
            .take_while(|&byte| char::from(byte) == BACKSLASH)
            .count();
        if backslashes % 2 == 0 {
            return Some(at);
        }
        index = at + wanted.len_utf8();
    }
    None
}

#[cfg(test)]
#[path = "../../../../../tests/dot-transcript/markdown/inline/link.rs"]
mod tests;
