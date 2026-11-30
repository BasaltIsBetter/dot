use super::*;

const RUST_FENCE: Fence = Fence {
    marker: BACKTICK,
    length: 3,
    language: CodeLanguage::Rust,
};

fn heading(skip: usize) -> Opening {
    Opening::Prose {
        skip,
        heading: true,
    }
}

#[test]
fn takes_an_ordinary_line_for_prose() {
    assert_eq!(opening("plain", None, false), Some(Opening::PLAIN));
    assert_eq!(opening("- item", None, false), Some(Opening::PLAIN));
}

#[test]
fn waits_while_a_line_is_only_spaces() {
    assert_eq!(opening("", None, false), None);
    assert_eq!(opening("   ", None, false), None);
    assert_eq!(opening("", None, true), Some(Opening::PLAIN));
    assert_eq!(opening("   ", None, true), Some(Opening::PLAIN));
}

#[test]
fn reads_a_heading_of_one_to_six_hashes() {
    assert_eq!(opening("# Title", None, false), Some(heading(2)));
    assert_eq!(opening("###### t", None, false), Some(heading(7)));
    assert_eq!(opening("##   t", None, false), Some(heading(5)));
    assert_eq!(opening("   # t", None, false), Some(heading(5)));
}

#[test]
fn takes_no_heading_from_other_hashes() {
    assert_eq!(opening("####### t", None, false), Some(Opening::PLAIN));
    assert_eq!(opening("#tag", None, false), Some(Opening::PLAIN));
    assert_eq!(opening("    # t", None, false), Some(Opening::PLAIN));
}

#[test]
fn waits_for_the_title_of_a_heading() {
    assert_eq!(opening("#", None, false), None);
    assert_eq!(opening("## ", None, false), None);
    assert_eq!(opening("#", None, true), Some(heading(1)));
    assert_eq!(opening("## ", None, true), Some(heading(3)));
}

#[test]
fn opens_a_block_with_its_language_once_the_line_is_whole() {
    assert_eq!(opening("```rust", None, false), None);
    assert_eq!(
        opening("```rust", None, true),
        Some(Opening::Opens(RUST_FENCE))
    );
    let tildes = Fence {
        marker: TILDE,
        length: 4,
        language: CodeLanguage::Python,
    };
    assert_eq!(
        opening("  ~~~~ py", None, true),
        Some(Opening::Opens(tildes))
    );
}

#[test]
fn waits_while_a_short_run_of_backticks_may_grow() {
    assert_eq!(opening("``", None, false), None);
    assert_eq!(opening("``", None, true), Some(Opening::PLAIN));
    assert_eq!(opening("``x", None, false), Some(Opening::PLAIN));
    assert_eq!(opening("~~strike", None, false), Some(Opening::PLAIN));
}

#[test]
fn takes_backticks_followed_by_a_backtick_for_prose() {
    assert_eq!(opening("``` a`b", None, true), Some(Opening::PLAIN));
    let tildes = opening("~~~ a`b", None, true);
    assert!(matches!(tildes, Some(Opening::Opens(_))));
}

#[test]
fn keeps_the_rows_of_a_table() {
    assert_eq!(opening("| a | b |", None, false), Some(Opening::Table));
    assert_eq!(opening("  |x", None, false), Some(Opening::Table));
}

#[test]
fn closes_a_block_with_as_many_markers_or_more() {
    assert_eq!(
        opening("```", Some(&RUST_FENCE), true),
        Some(Opening::Closes)
    );
    assert_eq!(
        opening("  ````  ", Some(&RUST_FENCE), true),
        Some(Opening::Closes)
    );
    assert_eq!(opening("```", Some(&RUST_FENCE), false), None);
}

#[test]
fn takes_any_other_line_of_a_block_for_code() {
    assert_eq!(opening("``", Some(&RUST_FENCE), true), Some(Opening::Code));
    assert_eq!(
        opening("```rust", Some(&RUST_FENCE), false),
        Some(Opening::Code)
    );
    assert_eq!(opening("~~~", Some(&RUST_FENCE), true), Some(Opening::Code));
    assert_eq!(
        opening("let x", Some(&RUST_FENCE), false),
        Some(Opening::Code)
    );
    assert_eq!(
        opening("# not a heading", Some(&RUST_FENCE), false),
        Some(Opening::Code)
    );
    assert_eq!(opening("", Some(&RUST_FENCE), true), Some(Opening::Code));
    assert_eq!(opening("", Some(&RUST_FENCE), false), None);
}

#[test]
fn tells_the_language_by_its_name_or_its_extension() {
    assert_eq!(language_of("rust"), CodeLanguage::Rust);
    assert_eq!(language_of("rs"), CodeLanguage::Rust);
    assert_eq!(language_of("rust,ignore"), CodeLanguage::Rust);
    assert_eq!(language_of("Python title"), CodeLanguage::Python);
    assert_eq!(language_of("python3"), CodeLanguage::Python);
    assert_eq!(language_of("typescript"), CodeLanguage::Script);
    assert_eq!(language_of("javascript"), CodeLanguage::Script);
    assert_eq!(language_of("node"), CodeLanguage::Script);
    assert_eq!(language_of("tsx"), CodeLanguage::Script);
    assert_eq!(language_of("golang"), CodeLanguage::Go);
    assert_eq!(language_of("bash"), CodeLanguage::Shell);
    assert_eq!(language_of("shell"), CodeLanguage::Shell);
    assert_eq!(language_of("console"), CodeLanguage::Shell);
    assert_eq!(language_of("shellsession"), CodeLanguage::Shell);
    assert_eq!(language_of("c++"), CodeLanguage::CFamily);
    assert_eq!(language_of("csharp"), CodeLanguage::CFamily);
    assert_eq!(language_of("c#"), CodeLanguage::CFamily);
    assert_eq!(language_of("kotlin"), CodeLanguage::CFamily);
    assert_eq!(language_of("objc"), CodeLanguage::CFamily);
    assert_eq!(language_of("objective-c"), CodeLanguage::CFamily);
    assert_eq!(language_of("yaml"), CodeLanguage::Config);
    assert_eq!(language_of("json"), CodeLanguage::Plain);
    assert_eq!(language_of(""), CodeLanguage::Plain);
}
