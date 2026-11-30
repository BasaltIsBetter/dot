use crate::cut::{Limits, Lines, outline};
use crate::note::{NEW_LINE, push_line};

const LINE_BREAK: u8 = b'\n';
const SHARE_OF_THE_CUT_FOR_ITS_OUTLINE: usize = 4;

struct Cut {
    first: usize,
    last: usize,
    numbering: Lines,
}

impl Cut {
    const fn lines(&self) -> usize {
        self.last + 1 - self.first
    }

    fn said(&self, opened: bool) -> String {
        let lines = self.lines();
        let among = if opened {
            "; among them, these open a block"
        } else {
            ""
        };
        match self.numbering {
            Lines::AsPrinted => format!(
                "[+{lines} lines cut: {} to {} of this output{among}]",
                self.first, self.last
            ),
            Lines::Rewritten => format!("[+{lines} lines cut{among}]"),
        }
    }

    fn goes_on(&self) -> String {
        match self.numbering {
            Lines::AsPrinted => format!("[the output goes on at line {}]", self.last + 1),
            Lines::Rewritten => "[the output goes on]".to_owned(),
        }
    }
}

pub(super) fn cut(text: &str, limits: &Limits, numbering: Lines) -> Option<String> {
    if text.len() <= limits.cut_above {
        return None;
    }
    let bytes = text.as_bytes();
    let head = after_the_last_line_break(&bytes[..limits.kept_from_the_start])
        .or_else(|| after_the_first_line(bytes))?;
    let kept_from_the_end = limits.kept - limits.kept_from_the_start;
    let tail = before_the_tail(bytes, text.len() - kept_from_the_end);
    let middle = text.get(head..tail).filter(|middle| !middle.is_empty())?;

    let first = text[..head].matches(NEW_LINE).count() + 1;
    let cut = Cut {
        first,
        last: first + middle.lines().count() - 1,
        numbering,
    };
    let opened = if limits.outlined {
        let numbered_from = (numbering == Lines::AsPrinted).then_some(first);
        outline::of(
            middle,
            numbered_from,
            middle.len() / SHARE_OF_THE_CUT_FOR_ITS_OUTLINE,
        )
    } else {
        Vec::new()
    };

    let mut shorter = String::with_capacity(limits.kept + middle.len() / 2);
    shorter.push_str(&text[..head]);
    push_note(&mut shorter, &cut, &opened);
    shorter.push_str(&text[tail..]);
    Some(shorter)
}

fn after_the_last_line_break(start: &[u8]) -> Option<usize> {
    start
        .iter()
        .rposition(|&byte| byte == LINE_BREAK)
        .map(|at| at + 1)
}

fn after_the_first_line(bytes: &[u8]) -> Option<usize> {
    bytes
        .iter()
        .position(|&byte| byte == LINE_BREAK)
        .map(|at| at + 1)
}

fn before_the_tail(bytes: &[u8], wanted: usize) -> usize {
    bytes[wanted - 1..]
        .iter()
        .position(|&byte| byte == LINE_BREAK)
        .map_or(bytes.len(), |at| wanted + at)
}

fn push_note(shorter: &mut String, cut: &Cut, opened: &[String]) {
    push_line(shorter, &cut.said(!opened.is_empty()));
    if opened.is_empty() {
        return;
    }
    for line in opened {
        push_line(shorter, line);
    }
    push_line(shorter, &cut.goes_on());
}

#[cfg(test)]
#[path = "../../../../tests/dot-compact/cut/middle.rs"]
mod tests;
