use super::*;

#[test]
fn counts_what_was_left_out_between_square_brackets() {
    assert_eq!(
        left_out(12, "lines: build progress"),
        "[+12 lines: build progress]"
    );
}

#[test]
fn ends_like_the_original_text() {
    assert_eq!(finish("a\nb\n".to_owned(), "x\ny"), "a\nb");
    assert_eq!(finish("a\nb\n".to_owned(), "x\ny\n"), "a\nb\n");
    assert_eq!(finish("a".to_owned(), "x"), "a");
}

#[test]
fn pushes_a_line_with_its_ending() {
    let mut text = String::from("a\n");

    push_line(&mut text, "b");

    assert_eq!(text, "a\nb\n");
}

#[test]
fn adds_a_last_line_that_ends_like_the_original_text() {
    let note = || Some("[+3 chars drawn over by carriage returns]".to_owned());

    assert_eq!(
        with_a_last_line(Cow::Borrowed("a\nb\n"), note(), "x\n"),
        "a\nb\n[+3 chars drawn over by carriage returns]\n"
    );
    assert_eq!(
        with_a_last_line(Cow::Borrowed("a\nb"), note(), "x"),
        "a\nb\n[+3 chars drawn over by carriage returns]"
    );
    assert_eq!(
        with_a_last_line(Cow::Borrowed(""), note(), ""),
        "[+3 chars drawn over by carriage returns]"
    );
    assert!(matches!(
        with_a_last_line(Cow::Borrowed("a\n"), None, "a\n"),
        Cow::Borrowed("a\n")
    ));
}
