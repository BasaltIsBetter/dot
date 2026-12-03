use crate::code::{CodeLanguage, code_inks};
use crate::ink::Ink;
use crate::markdown::style::{Face, Style};

const KEYWORD_RECEDES: u8 = 1;
const PUNCTUATION_RECEDES: u8 = 2;

pub(super) const HEADING: Look = Look {
    style: Style {
        face: Face::Bold,
        ground: false,
        struck: false,
        underlined: false,
        ruled: false,
    },
    recede: 0,
};

/// How the shown text looks from a byte on: its style, and how many levels of ink it recedes
/// below the ink of its entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Look {
    pub(crate) style: Style,
    pub(crate) recede: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Styled {
    pub(crate) start: u32,
    pub(crate) look: Look,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Looks(Vec<Styled>);

impl Styled {
    pub(crate) fn offset(self) -> usize {
        usize::try_from(self.start).unwrap_or(usize::MAX)
    }
}

impl Looks {
    pub(super) fn as_slice(&self) -> &[Styled] {
        &self.0
    }

    pub(super) fn set(&mut self, at: usize, look: Look) {
        let effective = self.0.last().map_or(Look::default(), |styled| styled.look);
        if effective != look {
            let start = u32::try_from(at).unwrap_or(u32::MAX);
            self.0.push(Styled { start, look });
        }
    }

    pub(super) fn replace_from(&mut self, from: usize, looks: &[(usize, Look)]) {
        let kept = self.0.partition_point(|styled| styled.offset() < from);
        self.0.truncate(kept);
        for &(offset, look) in looks {
            self.set(from + offset, look);
        }
    }

    pub(super) fn shrink_to_fit(&mut self) {
        self.0.shrink_to_fit();
    }
}

pub(super) fn replace_tail(text: &mut String, from: usize, shown: &str) -> Option<usize> {
    let old = &text[from..];
    let same = common_prefix(old, shown);
    if same == old.len() && same == shown.len() {
        return None;
    }
    text.truncate(from + same);
    text.push_str(&shown[same..]);
    Some(from + same)
}

pub(super) fn code_looks(line: &str, language: CodeLanguage) -> Vec<(usize, Look)> {
    code_inks(line, language)
        .into_iter()
        .map(|(range, ink)| {
            let recede = match ink {
                Ink::Full => 0,
                Ink::Secondary => KEYWORD_RECEDES,
                _ => PUNCTUATION_RECEDES,
            };
            let look = Look {
                recede,
                ..Look::default()
            };
            (range.start, look)
        })
        .collect()
}

fn common_prefix(old: &str, new: &str) -> usize {
    old.chars()
        .zip(new.chars())
        .take_while(|(old, new)| old == new)
        .map(|(character, _)| character.len_utf8())
        .sum()
}

#[cfg(test)]
#[path = "../../../../tests/dot-transcript/markdown/shown.rs"]
mod tests;
