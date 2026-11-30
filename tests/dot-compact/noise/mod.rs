use proptest::prelude::*;

use super::*;

fn cleaned(output: &str) -> String {
    clean(output).text.into_owned()
}

fn drawn_over(unfinished: &str) -> usize {
    unfinished
        .trim_end_matches(CARRIAGE_RETURN)
        .rfind(CARRIAGE_RETURN)
        .map_or(0, |last| last + 1)
}

#[test]
fn a_quiet_output_is_not_copied() {
    assert!(matches!(
        clean("plain\ntext\n").text,
        Cow::Borrowed("plain\ntext\n")
    ));
    assert!(matches!(
        clean("windows\r\nlines\r\n").text,
        Cow::Borrowed("windows\r\nlines\r\n")
    ));
}

#[test]
fn removes_colours_and_cursor_moves() {
    assert_eq!(
        cleaned("\u{1b}[1;31merror\u{1b}[0m: no\u{1b}[K\n"),
        "error: no\n"
    );
}

#[test]
fn removes_a_window_title_ended_by_a_bell_or_by_a_string_end() {
    assert_eq!(cleaned("\u{1b}]0;title\u{7}text"), "text");
    assert_eq!(cleaned("\u{1b}]8;;https://example.com\u{1b}\\link"), "link");
    assert_eq!(cleaned("\u{1b}]0;a\u{1b}b\u{7}text"), "text");
}

#[test]
fn keeps_only_what_a_progress_bar_drew_last_and_counts_what_it_drew_over() {
    let progress = clean("10%\r50%\r100%\ndone\n");

    assert_eq!(progress.text, "100%\ndone\n");
    assert_eq!(progress.drawn_over, 6);
}

#[test]
fn counts_the_records_of_an_output_whose_lines_end_with_a_carriage_return_alone() {
    let records = clean("a,1\rb,2\rc,3\r");

    assert_eq!(records.text, "c,3\r");
    assert_eq!(records.drawn_over, 6);
}

#[test]
fn counts_only_what_could_be_read_of_what_was_drawn_over() {
    let coloured = clean("\u{1b}[32m10%\u{1b}[0m\r\r20%\n");

    assert_eq!(coloured.text, "20%\n");
    assert_eq!(coloured.drawn_over, 3);
}

#[test]
fn keeps_windows_line_endings_for_claude_and_drops_them_for_a_person() {
    assert_eq!(cleaned("a\r\nb\r\n"), "a\r\nb\r\n");
    assert_eq!(cleaned("\u{1b}[1ma\u{1b}[0m\r\n"), "a\r\n");
    assert_eq!(readable("a\r\nb\r\n"), "a\nb\n");
    assert_eq!(clean("a\r\nb\r\n").drawn_over, 0);
}

#[test]
fn an_escape_cut_short_removes_the_rest_of_its_line_only() {
    assert_eq!(cleaned("a\u{1b}[31\nb"), "a\nb");
    assert_eq!(cleaned("a\u{1b}"), "a");
    assert_eq!(cleaned("a\u{1b}]0;never ended\nb"), "a\nb");
}

#[test]
fn removes_the_choice_of_a_character_set_with_the_letter_that_ends_it() {
    assert_eq!(cleaned("\u{1b}[1mok\u{1b}(B\u{1b}[m done\n"), "ok done\n");
    assert_eq!(cleaned("a\u{1b}#8b\u{1b}7c\u{1b}%/Gd\n"), "abcd\n");
    assert_eq!(cleaned("a\u{1b}(\nb"), "a\nb");
    assert_eq!(cleaned("a\u{1b}é b\n"), "a b\n");
}

#[test]
fn removes_only_colours_from_a_diff() {
    assert_eq!(
        without_colours("\u{1b}[32m+a\rb\u{1b}[0m\r\n-c\r\n"),
        "+a\rb\r\n-c\r\n"
    );
    assert_eq!(without_colours("a\u{1b}[31\nb"), "a\nb");
    assert!(matches!(without_colours("+a\rb\n"), Cow::Borrowed(_)));
}

#[test]
fn says_what_was_drawn_over_only_when_something_was() {
    assert_eq!(
        drawn_over_note(42).as_deref(),
        Some("[+42 chars drawn over by carriage returns]")
    );
    assert_eq!(drawn_over_note(0), None);
}

#[test]
fn finds_what_a_new_piece_draws_over_without_reading_the_line_again() {
    assert_eq!(drawn_over_after("10%", "\r20%"), 4);
    assert_eq!(drawn_over_after("10%\r", "20%"), 4);
    assert_eq!(drawn_over_after("10%\r", "\r"), 0);
    assert_eq!(drawn_over_after("10%", " done"), 0);
    assert_eq!(drawn_over_after("", ""), 0);
    assert_eq!(drawn_over_after("10%\r\r", "20%\r30%\r"), 9);
}

#[test]
fn tells_whether_a_line_is_drawn_again() {
    assert!(redraws("10%\r20%", false));
    assert!(redraws("20%", true));
    assert!(!redraws("20%", false));
    assert!(!redraws("20%\r", false));
    assert!(!redraws("\r\r", true));
    assert!(!redraws("", true));
}

#[test]
fn counts_the_characters_a_reader_would_see() {
    assert_eq!(visible_length("abc"), 3);
    assert_eq!(visible_length("\u{1b}[31mé\u{1b}[0m\r"), 1);
    assert_eq!(visible_length("\u{1b}]0;title\u{7}ab"), 2);
    assert_eq!(visible_length(""), 0);
}

#[test]
fn looks_for_the_bytes_of_an_escape_and_of_a_carriage_return() {
    assert_eq!(NOISY_BYTES.map(char::from), [ESCAPE, CARRIAGE_RETURN]);
    assert!(matches!(
        clean("é ─ ✓ no noise in other bytes").text,
        Cow::Borrowed(_)
    ));
    assert!(matches!(clean("a\rb").text, Cow::Owned(_)));
    assert!(matches!(clean("\u{1b}[31mred").text, Cow::Owned(_)));
    assert!(matches!(readable("a\r\nb"), Cow::Owned(_)));
    assert!(matches!(readable("plain"), Cow::Borrowed(_)));
}

fn earlier_readable(output: &str) -> String {
    let mut cleaned = String::with_capacity(output.len());
    for (index, line) in output.split('\n').enumerate() {
        if index > 0 {
            cleaned.push('\n');
        }
        let last = line
            .rsplit('\r')
            .find(|drawn| !drawn.is_empty())
            .unwrap_or_default();
        earlier_strip_escapes(last, &mut cleaned);
    }
    cleaned
}

fn earlier_strip_escapes(line: &str, into: &mut String) {
    let mut characters = line.chars().peekable();
    while let Some(character) = characters.next() {
        if character != ESCAPE {
            into.push(character);
            continue;
        }
        match characters.next() {
            Some(CONTROL_SEQUENCE) => {
                for character in characters.by_ref() {
                    if (FIRST_FINAL..=LAST_FINAL).contains(&character) {
                        break;
                    }
                }
            }
            Some(SYSTEM_COMMAND) => {
                while let Some(character) = characters.next() {
                    let ends_here = character == BELL
                        || (character == ESCAPE && characters.next_if_eq(&STRING_END).is_some());
                    if ends_here {
                        break;
                    }
                }
            }
            Some(first) if INTERMEDIATES.contains(&first) => {
                for character in characters.by_ref() {
                    if !INTERMEDIATES.contains(&character) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
}

fn terminal_output() -> impl Strategy<Value = String> {
    "[ab é\u{1b}\u{7}\\[\\]()#%;0-9@~\\\\\r\n]{0,80}"
}

proptest! {
    #[test]
    fn forgetting_what_was_drawn_over_changes_nothing_of_the_line(
        unfinished in "[a-c\r]{0,12}",
        then in "[a-c\r]{0,6}",
    ) {
        let kept = &unfinished[drawn_over(&unfinished)..];
        let shortened = format!("{kept}{then}\n");
        let whole = format!("{unfinished}{then}\n");

        prop_assert_eq!(cleaned(&shortened), cleaned(&whole));
    }

    #[test]
    fn a_new_piece_draws_over_what_the_whole_line_would_say(
        earlier in "[a-c\r]{0,12}",
        piece in "[a-c\r]{0,8}",
    ) {
        let earlier = &earlier[drawn_over(&earlier)..];
        let whole = format!("{earlier}{piece}");

        prop_assert_eq!(drawn_over_after(earlier, &piece), drawn_over(&whole));
    }

    #[test]
    fn nothing_of_the_terminal_is_left_but_line_endings(output in any::<String>()) {
        let cleaned = cleaned(&output);

        prop_assert!(!cleaned.contains(ESCAPE));
        prop_assert!(!redraws_a_line(&cleaned));
        prop_assert!(cleaned.len() <= output.len());
    }

    #[test]
    fn reads_for_a_person_as_it_did_one_character_at_a_time(output in terminal_output()) {
        prop_assert_eq!(readable(&output), earlier_readable(&output));
    }

    #[test]
    fn a_person_reads_what_claude_reads_without_its_line_endings(output in terminal_output()) {
        let what_claude_reads = cleaned(&output);

        prop_assert_eq!(readable(&what_claude_reads), readable(&output));
    }

    #[test]
    fn counts_every_character_drawn_over(output in "[ab\r\n]{0,60}") {
        let drawn_over = clean(&output).drawn_over;
        let kept = cleaned(&output);
        let letters = |text: &str| text.chars().filter(|drawn| drawn.is_alphabetic()).count();

        prop_assert_eq!(letters(&kept) + drawn_over, letters(&output));
    }

    #[test]
    fn text_without_terminal_noise_stays_as_it_is(output in "[a-zA-Z0-9 \n:/.é-]{0,200}") {
        prop_assert_eq!(cleaned(&output), output.as_str());
        prop_assert_eq!(clean(&output).drawn_over, 0);
    }
}

#[test]
fn finds_a_redrawn_line_past_any_number_of_line_endings() {
    assert!(!redraws_a_line("a\r\nb\r\r\nc\r"));
    assert!(redraws_a_line("a\r\nb\r\r\nc\rd"));
    assert!(redraws_a_line("\r\rx"));
    assert!(!redraws_a_line("\r\r"));
    assert!(!redraws_a_line(""));
}
