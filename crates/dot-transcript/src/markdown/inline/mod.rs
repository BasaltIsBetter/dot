mod link;
mod pair;
mod run;
mod scan;

use crate::markdown::shown::Look;
use crate::markdown::style::{Face, Style};

use self::pair::pair;
use self::run::{Role, Stress};
use self::scan::{Scanned, Scanner, Token};

const OPEN_BRACKET: char = '[';
const SPACE: char = ' ';
const ADDRESS_RECEDES: u8 = 2;
const ADDRESS_OPENS: &str = " (";
const ADDRESS_CLOSES: &str = ")";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Decoded {
    pub(super) text: String,
    pub(super) looks: Vec<(usize, Look)>,
    pub(super) settled: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Stresses {
    strong: u16,
    emphasis: u16,
    strike: u16,
}

#[derive(Debug, Default)]
struct Out {
    text: String,
    looks: Vec<(usize, Look)>,
}

pub(super) fn decode(raw: &str, before: Option<char>, open: bool, base: Look) -> Decoded {
    let mut scanned = Scanner::new(raw, open, false).scan(before);
    let paired = pair(&mut scanned.runs, open);
    let mut out = Out::default();
    assemble(raw, &scanned, base, &mut out);
    Decoded {
        text: out.text,
        looks: out.looks,
        settled: !(scanned.unsettled || paired.optimistic || paired.withheld),
    }
}

fn assemble(raw: &str, scanned: &Scanned, base: Look, out: &mut Out) {
    let mut stresses = Stresses::default();
    for token in &scanned.tokens {
        match token {
            Token::Text(range) => out.push(&raw[range.clone()], stresses.on(base)),
            Token::Run { index, start } => {
                for (offset, role) in scanned.runs[*index].roles.iter().enumerate() {
                    let at = start + offset;
                    match *role {
                        Role::Literal => out.push(&raw[at..=at], stresses.on(base)),
                        Role::Hidden => {}
                        Role::Opens(stress) => stresses.add(stress),
                        Role::Closes(stress) => stresses.remove(stress),
                        Role::Withheld => return,
                    }
                }
            }
            Token::Code { content, closed } => {
                let code = &raw[content.clone()];
                let code = if *closed { stripped(code) } else { code };
                out.push(code, grounded(stresses.on(base)));
            }
            Token::Link { text, address } => {
                let look = stresses.on(base);
                link(&raw[text.clone()], &raw[address.clone()], look, out);
            }
            Token::Withheld => return,
        }
    }
}

fn link(words: &str, address: &str, look: Look, out: &mut Out) {
    let mut inner = Scanner::new(words, false, true).scan(Some(OPEN_BRACKET));
    pair(&mut inner.runs, false);
    assemble(words, &inner, look, out);
    if address.is_empty() || address == words {
        return;
    }
    let receding = Look {
        recede: look.recede.saturating_add(ADDRESS_RECEDES),
        ..look
    };
    for piece in [ADDRESS_OPENS, address, ADDRESS_CLOSES] {
        out.push(piece, receding);
    }
}

fn stripped(code: &str) -> &str {
    let padded = code.starts_with(SPACE) && code.ends_with(SPACE);
    if padded && !code.bytes().all(|byte| char::from(byte) == SPACE) {
        return &code[1..code.len() - 1];
    }
    code
}

const fn grounded(look: Look) -> Look {
    Look {
        style: Style {
            ground: true,
            ..look.style
        },
        ..look
    }
}

impl Stresses {
    const fn add(&mut self, stress: Stress) {
        match stress {
            Stress::Strong => self.strong = self.strong.saturating_add(1),
            Stress::Emphasis => self.emphasis = self.emphasis.saturating_add(1),
            Stress::Strike => self.strike = self.strike.saturating_add(1),
        }
    }

    const fn remove(&mut self, stress: Stress) {
        match stress {
            Stress::Strong => self.strong = self.strong.saturating_sub(1),
            Stress::Emphasis => self.emphasis = self.emphasis.saturating_sub(1),
            Stress::Strike => self.strike = self.strike.saturating_sub(1),
        }
    }

    const fn on(self, base: Look) -> Look {
        let face = Face::of(
            base.style.face.is_bold() || self.strong > 0,
            base.style.face.is_italic() || self.emphasis > 0,
        );
        Look {
            style: Style {
                face,
                ground: base.style.ground,
                struck: base.style.struck || self.strike > 0,
                ..base.style
            },
            recede: base.recede,
        }
    }
}

impl Out {
    fn push(&mut self, piece: &str, look: Look) {
        if piece.is_empty() {
            return;
        }
        if self.looks.last().is_none_or(|&(_, last)| last != look) {
            self.looks.push((self.text.len(), look));
        }
        self.text.push_str(piece);
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-transcript/markdown/inline/mod.rs"]
mod tests;
