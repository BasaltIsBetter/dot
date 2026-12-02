use proptest::prelude::*;

use super::*;

#[test]
fn reveals_the_characters_that_would_hide_or_reorder_text() {
    let hidden = [
        '\u{00ad}',
        '\u{061c}',
        '\u{180e}',
        '\u{200b}',
        '\u{200d}',
        '\u{200f}',
        '\u{2028}',
        '\u{202a}',
        '\u{202e}',
        '\u{2060}',
        '\u{2064}',
        '\u{2066}',
        '\u{2069}',
        '\u{206f}',
        '\u{feff}',
        '\u{fff9}',
        '\u{fffb}',
        '\u{e0000}',
        '\u{e0041}',
        '\u{e007f}',
        '\u{034f}',
        '\u{115f}',
        '\u{1160}',
        '\u{17b4}',
        '\u{17b5}',
        '\u{180b}',
        '\u{180f}',
        '\u{2800}',
        '\u{3164}',
        '\u{fe00}',
        '\u{fe0f}',
        '\u{ffa0}',
        '\u{1bca0}',
        '\u{1bca3}',
        '\u{1d173}',
        '\u{1d17a}',
        '\u{e0100}',
        '\u{e01ef}',
    ];

    for character in hidden {
        assert_eq!(
            revealed(&format!("rm{character}x")),
            "rm\u{fffd}x",
            "{:x}",
            u32::from(character)
        );
    }
}

#[test]
fn keeps_what_shows_as_it_is() {
    let kept = [
        '\u{00ac}',
        '\u{00ae}',
        '\u{200a}',
        '\u{2027}',
        '\u{202f}',
        '\u{2065}',
        '\u{fefe}',
        '\u{fff8}',
        '\u{fffc}',
        '\u{dffff}',
        '\u{e0080}',
        '\u{115e}',
        '\u{180a}',
        '\u{2801}',
        '\u{3165}',
        '\u{fe10}',
        '\u{ffa1}',
        '\u{1bca4}',
        '\u{1d17b}',
        '\u{e01f0}',
        'é',
        '→',
    ];

    for character in kept {
        let text = format!("a{character}b");
        assert_eq!(revealed(&text), text, "{:x}", u32::from(character));
    }
    assert_eq!(revealed("a\tb\r\nc\u{7}"), "a    b\nc");
}

#[test]
fn keeps_two_combining_marks_on_a_letter() {
    for text in [
        "e\u{301}",
        "e\u{323}\u{302}",
        "Ω\u{1dc0}",
        "a\u{20d7}b",
        "z\u{fe20}\u{1ab0}",
    ] {
        assert_eq!(revealed(text), text, "{text:?}");
    }
}

#[test]
fn reveals_a_combining_mark_that_stacks_or_has_no_letter_under_it() {
    assert_eq!(
        revealed("e\u{301}\u{301}\u{301}\u{301}"),
        "e\u{301}\u{301}\u{fffd}\u{fffd}"
    );
    assert_eq!(revealed("\u{301}x"), "\u{fffd}x");
    assert_eq!(revealed("rm \u{336}-rf"), "rm \u{fffd}-rf");
    assert_eq!(revealed(";\u{338}"), ";\u{fffd}");
    assert_eq!(revealed("1\u{301}"), "1\u{fffd}");
    assert_eq!(revealed("\u{200b}\u{301}"), "\u{fffd}\u{fffd}");
    assert_eq!(
        revealed("e\u{301}e\u{301}\u{301}"),
        "e\u{301}e\u{301}\u{301}"
    );
}

proptest! {
    #[test]
    fn never_stacks_more_than_two_marks_nor_leaves_one_without_a_letter(text in "(\\PC|[\u{300}-\u{36f}]){0,60}") {
        let shown: Vec<char> = revealed(&text).chars().collect();

        for (at, &character) in shown.iter().enumerate() {
            if !is_among(character, &COMBINING_MARKS) {
                continue;
            }
            let before = shown[..at]
                .iter()
                .rev()
                .take_while(|&&earlier| is_among(earlier, &COMBINING_MARKS))
                .count();
            let letter = at.checked_sub(before + 1).map(|under| shown[under]);
            prop_assert!(before < MOST_MARKS_ON_A_LETTER, "{:?}", shown);
            prop_assert!(letter.is_some_and(char::is_alphabetic), "{:?}", shown);
        }
    }
}

proptest! {
    #[test]
    fn never_leaves_a_hidden_or_control_character(text in any::<String>()) {
        let shown = revealed(&text);

        for character in shown.chars() {
            prop_assert!(character == '\n' || !character.is_control());
            let hidden = INVISIBLE
                .iter()
                .any(|&(first, last)| (first..=last).contains(&character));
            prop_assert!(!hidden, "{:x}", u32::from(character));
        }
    }
}
