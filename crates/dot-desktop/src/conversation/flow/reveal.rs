use dot_transcript::normalized;

const SHOWN_INSTEAD: char = '\u{fffd}';
const INVISIBLE: [(char, char); 20] = [
    ('\u{00ad}', '\u{00ad}'),
    ('\u{034f}', '\u{034f}'),
    ('\u{061c}', '\u{061c}'),
    ('\u{115f}', '\u{1160}'),
    ('\u{17b4}', '\u{17b5}'),
    ('\u{180b}', '\u{180f}'),
    ('\u{200b}', '\u{200f}'),
    ('\u{2028}', '\u{202e}'),
    ('\u{2060}', '\u{2064}'),
    ('\u{2066}', '\u{206f}'),
    ('\u{2800}', '\u{2800}'),
    ('\u{3164}', '\u{3164}'),
    ('\u{fe00}', '\u{fe0f}'),
    ('\u{feff}', '\u{feff}'),
    ('\u{ffa0}', '\u{ffa0}'),
    ('\u{fff9}', '\u{fffb}'),
    ('\u{1bca0}', '\u{1bca3}'),
    ('\u{1d173}', '\u{1d17a}'),
    ('\u{e0000}', '\u{e007f}'),
    ('\u{e0100}', '\u{e01ef}'),
];
const COMBINING_MARKS: [(char, char); 5] = [
    ('\u{0300}', '\u{036f}'),
    ('\u{1ab0}', '\u{1aff}'),
    ('\u{1dc0}', '\u{1dff}'),
    ('\u{20d0}', '\u{20ff}'),
    ('\u{fe20}', '\u{fe2f}'),
];
const MOST_MARKS_ON_A_LETTER: usize = 2;

pub(crate) fn revealed(text: &str) -> String {
    revealed_within(text, usize::MAX)
}

pub(super) fn revealed_within(text: &str, room: usize) -> String {
    let mut marks_on_letter = None;
    normalized(text, room)
        .chars()
        .map(|character| {
            let (shown, marks) = revealed_character(character, marks_on_letter);
            marks_on_letter = marks;
            shown
        })
        .collect()
}

fn revealed_character(character: char, marks_on_letter: Option<usize>) -> (char, Option<usize>) {
    if character.is_ascii() {
        return (character, character.is_ascii_alphabetic().then_some(0));
    }
    if is_among(character, &INVISIBLE) {
        return (SHOWN_INSTEAD, None);
    }
    if !is_among(character, &COMBINING_MARKS) {
        return (character, character.is_alphabetic().then_some(0));
    }
    match marks_on_letter {
        Some(marks) if marks < MOST_MARKS_ON_A_LETTER => (character, Some(marks + 1)),
        _ => (SHOWN_INSTEAD, None),
    }
}

fn is_among(character: char, ranges: &[(char, char)]) -> bool {
    ranges
        .iter()
        .any(|&(first, last)| (first..=last).contains(&character))
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/conversation/flow/reveal.rs"]
mod tests;
