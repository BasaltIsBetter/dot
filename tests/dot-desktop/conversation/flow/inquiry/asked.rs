use super::*;
use crate::conversation::flow::inquiry::tests::{choice, question};

fn offered(label: &str) -> Offered {
    Offered::of(&choice(label))
}

#[test]
fn shows_the_recommendation_as_a_tag_rather_than_in_the_label() {
    for label in [
        "chrono (Recommended)",
        "chrono (recommended) ",
        "chrono (Recommandé)",
        "chrono (Recomendada)",
    ] {
        let shown = offered(label);
        assert_eq!(shown.label, "chrono", "{label}");
        assert!(shown.recommended, "{label}");
    }
}

#[test]
fn keeps_other_brackets_in_the_label() {
    for label in [
        "chrono (fast)",
        "(Recommended)",
        "chrono Recommended",
        "chrono (Recommended",
    ] {
        let shown = offered(label);
        assert_eq!(shown.label, label.trim_end(), "{label}");
        assert!(!shown.recommended, "{label}");
    }
}

#[test]
fn shows_hidden_characters_and_keeps_a_label_on_one_row() {
    let shown = offered("a\u{202e}b\nc\td");

    assert!(!shown.label.contains('\u{202e}'));
    assert!(!shown.label.contains('\n'));
    assert!(!shown.label.contains('\t'));
}

#[test]
fn keeps_a_preview_line_by_line_and_bounds_it() {
    let mut long = choice("x");
    long.preview = (0..100)
        .map(|line| format!("line {line}  "))
        .collect::<Vec<_>>()
        .join("\n");

    let shown = Offered::of(&long);

    assert_eq!(shown.preview.len(), MOST_PREVIEW_LINES);
    assert_eq!(shown.preview[1], "line 1");
    assert_eq!(Offered::of(&choice("x")).preview, Vec::<String>::new());
}

#[test]
fn one_choice_replaces_the_other_and_the_own_words() {
    let mut asked = Asked::of(&question("Scope", &["a", "b"], false));
    asked.write("mine");

    asked.pick(1);
    asked.pick(0);
    asked.pick(7);

    assert_eq!(asked.picked, [0]);
    assert_eq!(asked.own, "");
    asked.write("x");
    assert_eq!(asked.picked, Vec::<usize>::new());
}

#[test]
fn several_choices_toggle_and_keep_the_own_words() {
    let mut asked = Asked::of(&question("Checks", &["a", "b", "c"], true));
    asked.write("and more");

    asked.pick(2);
    asked.pick(0);
    asked.pick(2);

    assert_eq!(asked.picked, [0]);
    assert_eq!(asked.own, "and more");
    assert!(asked.is_next(4));
    assert!(asked.is_own(3));
    assert_eq!(asked.options(), 5);
}

#[test]
fn bounds_what_the_user_writes_and_leaves_out_control_characters() {
    let mut asked = Asked::of(&question("Scope", &["a", "b"], false));

    asked.write(&"x".repeat(LONGEST_OWN_WORDS + 50));
    asked.write("more");
    asked.erase();

    assert_eq!(asked.own.chars().count(), LONGEST_OWN_WORDS - 1);
    let mut other = Asked::of(&question("Scope", &["a", "b"], false));
    other.write("a\u{7}b\nc");
    assert_eq!(other.own, "ab c");
}

#[test]
fn a_question_is_answered_by_a_choice_or_by_words() {
    let mut asked = Asked::of(&question("Scope", &["a", "b"], false));
    assert!(!asked.is_answered());
    asked.write("w");
    assert!(asked.is_answered());
    assert_eq!(asked.answer().own, "w");
}
