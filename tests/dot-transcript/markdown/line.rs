use super::*;

#[test]
fn takes_a_plain_line_without_holding_it() {
    let mut plain = Markdown::default();
    let mut heading = Markdown::default();
    let mut text = String::new();

    plain.feed("one two", &mut text);
    heading.feed("# one", &mut text);

    assert_eq!(plain.line.raw.capacity(), 0);
    assert_ne!(heading.line.raw.capacity(), 0);
}

#[test]
fn waits_for_the_start_of_a_line_until_it_grows_too_long() {
    let mut markdown = Markdown::default();
    let mut text = String::new();

    let fence_and_more = format!("```{}", "a".repeat(LONGEST_OPENING - 4));
    markdown.feed(&fence_and_more, &mut text);
    assert_eq!(text, "");
    markdown.feed("a", &mut text);
    assert_eq!(text, "a".repeat(LONGEST_OPENING - 3));
}

#[test]
fn passes_plain_prose_and_tables_straight_through() {
    let mut markdown = Markdown::default();
    assert_eq!(markdown.passes("plain"), None);

    markdown.line.kind = Some(Kind::Prose(HEADING));
    assert_eq!(markdown.passes("plain"), Some(HEADING));
    assert_eq!(markdown.passes("a*b"), None);
    markdown.line.raw.push('*');
    assert_eq!(markdown.passes("plain"), None);

    markdown.line.raw.clear();
    markdown.line.kind = Some(Kind::Verbatim);
    assert_eq!(markdown.passes("| **a** |"), Some(Look::default()));
    markdown.line.kind = Some(Kind::Code(CodeLanguage::Rust));
    assert_eq!(markdown.passes("let"), None);
}

#[test]
fn tells_the_bytes_markdown_may_read() {
    for special in [b'*', b'_', b'~', b'`', b'[', b'\\'] {
        assert!(is_special(special));
    }
    for plain in [b'a', b' ', b'#', b'|', b']', b'('] {
        assert!(!is_special(plain));
    }
}
