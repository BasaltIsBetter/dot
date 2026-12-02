use dot_transcript::Ink;

use super::*;

#[test]
fn trims_spans_to_the_room_with_an_ellipsis() {
    let mut spans = vec![
        dot_transcript::Span::new("abc", Ink::Faint),
        dot_transcript::Span::new("defg", Ink::Full),
    ];
    trim_to(&mut spans, 5);
    assert_eq!(
        spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<String>(),
        "abcd…"
    );

    let mut fits = vec![dot_transcript::Span::new("ab", Ink::Full)];
    trim_to(&mut fits, 2);
    assert_eq!(fits[0].text, "ab");
}

#[test]
fn marks_the_hits_in_the_live_colour() {
    let spans = marked("abc", &[0, 2], Ink::Faint);

    assert_eq!(
        spans
            .iter()
            .map(|span| (span.text.as_str(), span.ink))
            .collect::<Vec<_>>(),
        [("a", Ink::Live), ("b", Ink::Faint), ("c", Ink::Live)]
    );
}
