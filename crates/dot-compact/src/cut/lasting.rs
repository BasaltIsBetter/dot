use crate::cut::Limits;
use crate::note::left_out;

const LINE_BREAK: u8 = b'\n';
const LONGEST_LINE_TOLD_WHOLE: usize = 64 * 1_024;
const CUT_CHARACTERS: &str = "chars";
const CONTINUATION_MARK: u8 = 0b1100_0000;
const CONTINUATION: u8 = 0b1000_0000;
const LONGEST_CONTINUATION: usize = 3;

/// What cuts an output while it still comes, burst by burst.
///
/// The start of a burst passes at once. Past it, only the end of the burst is kept, and the
/// lines between are counted: [`Burst::pause`] tells them, `[+312 lines cut]`, then what was
/// kept, and the next burst starts afresh. A burst no longer than a finished output may be is
/// told whole. Only whole lines are cut, nothing changes order, and a count always starts a line.
/// A line that has not ended waits for its end, for [`Burst::pause`], or for 64 KiB. A line
/// longer than 64 KiB keeps no more of its start than a line of a finished output may, and the
/// rest of it is counted, `[+70000 chars]`, where it ends or when the output pauses.
pub struct Burst {
    limits: Limits,
    passed: usize,
    kept: Vec<u8>,
    unfinished: Vec<u8>,
    lines_cut: usize,
    has_cut: bool,
    mid_line: bool,
    skipped: Option<usize>,
}

impl Burst {
    pub(crate) const fn within(limits: Limits) -> Self {
        Self {
            limits,
            passed: 0,
            kept: Vec::new(),
            unfinished: Vec::new(),
            lines_cut: 0,
            has_cut: false,
            mid_line: false,
            skipped: None,
        }
    }

    /// Takes the next piece of the output and returns what passes now.
    pub fn pass(&mut self, piece: &[u8]) -> Vec<u8> {
        let mut passing = Vec::new();
        let piece = self.skip_the_rest_of_a_long_line(piece, &mut passing);
        match piece.iter().rposition(|&byte| byte == LINE_BREAK) {
            Some(last_break) => {
                let (finished, unfinished) = piece.split_at(last_break + 1);
                self.unfinished.extend_from_slice(finished);
                let lines = std::mem::replace(&mut self.unfinished, unfinished.to_vec());
                for line in lines.split_inclusive(|&byte| byte == LINE_BREAK) {
                    self.take_line(line, &mut passing);
                }
            }
            None => self.unfinished.extend_from_slice(piece),
        }
        self.forget_the_middle();
        if self.unfinished.len() > LONGEST_LINE_TOLD_WHOLE {
            self.start_a_long_line(&mut passing);
        }
        passing
    }

    /// Returns what the burst held back, when the output pauses or ends: the count of the lines
    /// that were cut, the end of the burst, and the line that had not ended, or what was counted
    /// so far of a line too long to be told whole.
    pub fn pause(&mut self) -> Vec<u8> {
        let mut told = self.held();
        if self.skipped.is_some() {
            self.tell_what_was_skipped(&mut told, false);
        } else {
            let unfinished = std::mem::take(&mut self.unfinished);
            self.tell(&mut told, &unfinished);
        }
        self.passed = 0;
        told
    }

    /// Returns whether a burst lost lines, or the end of a line, since the output started,
    /// told yet or not.
    #[must_use]
    pub const fn has_cut(&self) -> bool {
        self.has_cut
    }

    /// Returns whether what the burst told last stops in the middle of a line, so that a note
    /// told after it has to start a line of its own.
    #[must_use]
    pub const fn is_mid_line(&self) -> bool {
        self.mid_line
    }

    /// Returns whether an output of `length` bytes may lose anything when it is told in one
    /// burst: one no longer than a finished output may be is told whole.
    #[must_use]
    pub const fn may_cut(&self, length: usize) -> bool {
        length > self.limits.cut_above
    }

    fn take_line(&mut self, line: &[u8], passing: &mut Vec<u8>) {
        let shortened;
        let line = if line.len() > LONGEST_LINE_TOLD_WHOLE + 1 {
            shortened = self.shortened(line);
            shortened.as_slice()
        } else {
            line
        };
        let passes = self.mid_line || self.passed < self.limits.kept_from_the_start;
        if !passes {
            self.kept.extend_from_slice(line);
            return;
        }
        self.passed += line.len();
        self.tell(passing, line);
    }

    fn shortened(&mut self, line: &[u8]) -> Vec<u8> {
        let ended = &line[..line.len() - 1];
        let start = character_boundary(ended, self.limits.longest_line);
        let rest = left_out(characters_in(&ended[start..]), CUT_CHARACTERS);
        self.has_cut = true;
        [&ended[..start], rest.as_bytes(), &[LINE_BREAK]].concat()
    }

    fn start_a_long_line(&mut self, passing: &mut Vec<u8>) {
        let held = self.held();
        passing.extend_from_slice(&held);
        let line = std::mem::take(&mut self.unfinished);
        let start = character_boundary(&line, self.limits.longest_line);
        self.passed += start;
        self.tell(passing, &line[..start]);
        self.skipped = Some(characters_in(&line[start..]));
        self.has_cut = true;
    }

    fn skip_the_rest_of_a_long_line<'a>(
        &mut self,
        piece: &'a [u8],
        passing: &mut Vec<u8>,
    ) -> &'a [u8] {
        let Some(skipped) = self.skipped.as_mut() else {
            return piece;
        };
        let Some(end) = piece.iter().position(|&byte| byte == LINE_BREAK) else {
            *skipped += characters_in(piece);
            return &[];
        };
        *skipped += characters_in(&piece[..end]);
        self.tell_what_was_skipped(passing, true);
        &piece[end + 1..]
    }

    fn tell_what_was_skipped(&mut self, told: &mut Vec<u8>, line_ends: bool) {
        let skipped = if line_ends {
            self.skipped.take()
        } else {
            self.skipped.replace(0)
        }
        .unwrap_or_default();
        let mut note = if skipped > 0 {
            left_out(skipped, CUT_CHARACTERS).into_bytes()
        } else {
            Vec::new()
        };
        if line_ends {
            note.push(LINE_BREAK);
        }
        self.tell(told, &note);
    }

    fn held(&mut self) -> Vec<u8> {
        let mut told = Vec::new();
        if self.lines_cut > 0 {
            let count = format!("[+{} lines cut]\n", self.lines_cut);
            self.tell(&mut told, count.as_bytes());
            self.lines_cut = 0;
        }
        let kept = std::mem::take(&mut self.kept);
        self.tell(&mut told, &kept);
        told
    }

    fn tell(&mut self, told: &mut Vec<u8>, bytes: &[u8]) {
        if let Some(&last) = bytes.last() {
            self.mid_line = last != LINE_BREAK;
        }
        told.extend_from_slice(bytes);
    }

    fn forget_the_middle(&mut self) {
        let most_kept = self.limits.cut_above - self.limits.kept_from_the_start;
        if self.kept.len() <= most_kept {
            return;
        }
        let kept_at_the_end = self.limits.kept - self.limits.kept_from_the_start;
        let wanted = self.kept.len() - kept_at_the_end;
        let last_line = self.kept[..self.kept.len() - 1]
            .iter()
            .rposition(|&byte| byte == LINE_BREAK)
            .map_or(0, |end| end + 1);
        let from = self.kept[wanted - 1..]
            .iter()
            .position(|&byte| byte == LINE_BREAK)
            .map_or(last_line, |end| (wanted + end).min(last_line));

        self.lines_cut += self.kept[..from]
            .split_inclusive(|&byte| byte == LINE_BREAK)
            .count();
        self.has_cut |= from > 0;
        self.kept.drain(..from);
    }
}

fn characters_in(bytes: &[u8]) -> usize {
    bytes.iter().filter(|&&byte| !is_continuation(byte)).count()
}

fn character_boundary(bytes: &[u8], wanted: usize) -> usize {
    let at = wanted.min(bytes.len());
    (at.saturating_sub(LONGEST_CONTINUATION)..=at)
        .rev()
        .find(|&boundary| {
            bytes
                .get(boundary)
                .is_none_or(|&byte| !is_continuation(byte))
        })
        .unwrap_or(at)
}

const fn is_continuation(byte: u8) -> bool {
    byte & CONTINUATION_MARK == CONTINUATION
}

#[cfg(test)]
#[path = "../../../../tests/dot-compact/cut/lasting.rs"]
mod tests;
