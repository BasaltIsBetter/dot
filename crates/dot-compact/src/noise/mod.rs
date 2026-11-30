mod repeat;
mod ruler;

use std::borrow::Cow;

use crate::note::{NEW_LINE, left_out};

pub(crate) use self::repeat::collapse;
pub(crate) use self::ruler::shorten as shorten_rulers;

const ESCAPE: char = '\u{1b}';
const BELL: char = '\u{7}';
const CARRIAGE_RETURN: char = '\r';
const NOISY_BYTES: [u8; 2] = [0x1b, b'\r'];
const CONTROL_SEQUENCE: char = '[';
const SYSTEM_COMMAND: char = ']';
const STRING_END: char = '\\';
const FIRST_FINAL: char = '@';
const LAST_FINAL: char = '~';
const INTERMEDIATES: std::ops::RangeInclusive<char> = ' '..='/';
const DRAWN_OVER: &str = "chars drawn over by carriage returns";

pub(crate) struct Cleaned<'a> {
    pub(crate) text: Cow<'a, str>,
    pub(crate) drawn_over: usize,
}

struct Drawn<'a> {
    last: &'a str,
    over: &'a str,
    ending: &'a str,
}

pub(crate) fn clean(output: &str) -> Cleaned<'_> {
    if !output.contains(ESCAPE) && !redraws_a_line(output) {
        return Cleaned {
            text: Cow::Borrowed(output),
            drawn_over: 0,
        };
    }
    let mut drawn_over = 0;
    let text = line_by_line(output, |line, cleaned| {
        let drawn = drawn(line);
        drawn_over += visible_length(drawn.over);
        strip_escapes(drawn.last, cleaned);
        cleaned.push_str(drawn.ending);
    });
    Cleaned {
        text: Cow::Owned(text),
        drawn_over,
    }
}

pub(crate) fn readable(output: &str) -> Cow<'_, str> {
    let bytes = output.as_bytes();
    if !NOISY_BYTES.iter().any(|noisy| bytes.contains(noisy)) {
        return Cow::Borrowed(output);
    }
    Cow::Owned(line_by_line(output, |line, cleaned| {
        strip_escapes(drawn(line).last, cleaned);
    }))
}

pub(crate) fn without_colours(output: &str) -> Cow<'_, str> {
    if !output.contains(ESCAPE) {
        return Cow::Borrowed(output);
    }
    Cow::Owned(line_by_line(output, strip_escapes))
}

pub(crate) fn drawn_over_note(drawn_over: usize) -> Option<String> {
    (drawn_over > 0).then(|| left_out(drawn_over, DRAWN_OVER))
}

pub(crate) fn drawn_over_after(earlier: &str, piece: &str) -> usize {
    let drawing = piece.trim_end_matches(CARRIAGE_RETURN);
    if let Some(last) = drawing.rfind(CARRIAGE_RETURN) {
        return earlier.len() + last + CARRIAGE_RETURN.len_utf8();
    }
    if !drawing.is_empty() && earlier.ends_with(CARRIAGE_RETURN) {
        return earlier.len();
    }
    0
}

pub(crate) fn redraws(line: &str, after_a_return: bool) -> bool {
    let drawing = line.trim_end_matches(CARRIAGE_RETURN);
    drawing.contains(CARRIAGE_RETURN) || (after_a_return && !drawing.is_empty())
}

pub(crate) fn visible_length(text: &str) -> usize {
    let mut length = 0;
    let mut rest = text;
    loop {
        let (plain, escaped) = match rest.split_once(ESCAPE) {
            Some((plain, escaped)) => (plain, Some(escaped)),
            None => (rest, None),
        };
        length += plain
            .chars()
            .filter(|&drawn| drawn != CARRIAGE_RETURN)
            .count();
        let Some(escaped) = escaped else {
            return length;
        };
        rest = after_the_escape(escaped);
    }
}

fn redraws_a_line(output: &str) -> bool {
    let mut rest = output;
    while let Some(at) = rest.find(CARRIAGE_RETURN) {
        rest = rest[at..].trim_start_matches(CARRIAGE_RETURN);
        if !rest.is_empty() && !rest.starts_with(NEW_LINE) {
            return true;
        }
    }
    false
}

fn line_by_line(output: &str, mut clean_line: impl FnMut(&str, &mut String)) -> String {
    let mut cleaned = String::with_capacity(output.len());
    for (index, line) in output.split(NEW_LINE).enumerate() {
        if index > 0 {
            cleaned.push(NEW_LINE);
        }
        clean_line(line, &mut cleaned);
    }
    cleaned
}

fn drawn(line: &str) -> Drawn<'_> {
    let drawing = line.trim_end_matches(CARRIAGE_RETURN);
    let ending = &line[drawing.len()..];
    match drawing.rfind(CARRIAGE_RETURN) {
        Some(last) => Drawn {
            last: &drawing[last + CARRIAGE_RETURN.len_utf8()..],
            over: &drawing[..last],
            ending,
        },
        None => Drawn {
            last: drawing,
            over: "",
            ending,
        },
    }
}

fn strip_escapes(line: &str, into: &mut String) {
    let mut rest = line;
    while let Some((plain, escaped)) = rest.split_once(ESCAPE) {
        into.push_str(plain);
        rest = after_the_escape(escaped);
    }
    into.push_str(rest);
}

fn after_the_escape(sequence: &str) -> &str {
    let mut characters = sequence.chars();
    match characters.next() {
        Some(CONTROL_SEQUENCE) => after_a_control_sequence(characters.as_str()),
        Some(SYSTEM_COMMAND) => after_a_system_command(characters.as_str()),
        Some(first) if INTERMEDIATES.contains(&first) => after_a_designation(characters),
        _ => characters.as_str(),
    }
}

fn after_a_control_sequence(sequence: &str) -> &str {
    sequence
        .find(|drawn: char| (FIRST_FINAL..=LAST_FINAL).contains(&drawn))
        .map_or("", |last| &sequence[last + 1..])
}

fn after_a_designation(mut characters: std::str::Chars<'_>) -> &str {
    loop {
        match characters.next() {
            Some(drawn) if INTERMEDIATES.contains(&drawn) => {}
            _ => return characters.as_str(),
        }
    }
}

fn after_a_system_command(sequence: &str) -> &str {
    let mut rest = sequence;
    while let Some(at) = rest.find([BELL, ESCAPE]) {
        let ended_by_a_bell = rest[at..].starts_with(BELL);
        let after = &rest[at + 1..];
        if ended_by_a_bell {
            return after;
        }
        if let Some(after_the_end) = after.strip_prefix(STRING_END) {
            return after_the_end;
        }
        rest = after;
    }
    ""
}

#[cfg(test)]
#[path = "../../../../tests/dot-compact/noise/mod.rs"]
mod tests;
