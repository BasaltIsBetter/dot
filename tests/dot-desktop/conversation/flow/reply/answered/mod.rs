use dot_api::AnsweredQuestion;

use super::*;
use crate::conversation::flow::tests::IdTranslator;

fn scope() -> AnsweredQuestion {
    AnsweredQuestion {
        header: "Scope".to_owned(),
        picked: vec!["tests".to_owned(), "docs".to_owned()],
        own: "and benches".to_owned(),
    }
}

fn depth() -> AnsweredQuestion {
    AnsweredQuestion {
        header: "Depth".to_owned(),
        picked: vec!["deep".to_owned()],
        own: String::new(),
    }
}

#[test]
fn gives_each_answer_its_label_and_what_was_said() {
    let lines = footnote(&[scope(), depth()], &IdTranslator);

    assert_eq!(
        lines,
        [
            (
                "footnote-label Scope ".to_owned(),
                "tests, docs, quote-openand benchesquote-close".to_owned()
            ),
            ("footnote-label Depth ".to_owned(), "deep".to_owned()),
        ]
    );
}

#[test]
fn shows_what_hides_in_a_header_or_an_answer() {
    let hidden = AnsweredQuestion {
        header: "Sco\u{2800}pe".to_owned(),
        picked: Vec::new(),
        own: "a\u{2800}b".to_owned(),
    };

    let lines = footnote(&[hidden], &IdTranslator);

    assert!(!lines[0].0.contains('\u{2800}'), "{lines:?}");
    assert!(!lines[0].1.contains('\u{2800}'), "{lines:?}");
}

#[test]
fn sums_the_answers_up_on_one_line_when_there_is_no_prompt() {
    let line = summed_up(&[scope(), depth()], &IdTranslator);

    assert_eq!(
        line,
        "? 1. Scope  tests, docs, quote-openand benchesquote-close · 2. Depth  deep"
    );
}
