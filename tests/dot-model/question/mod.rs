use proptest::prelude::*;
use serde_json::json;

use super::*;

fn input() -> Value {
    json!({
        "questions": [
            {
                "question": "Which library should we use?",
                "header": "Library",
                "options": [
                    {"label": "chrono (Recommended)", "description": "the usual one"},
                    {"label": "jiff", "description": "newer", "preview": "use jiff::Zoned;"}
                ],
                "multiSelect": false
            },
            {
                "question": "Which checks?",
                "header": "Checks",
                "description": "Each check adds a minute.",
                "options": [
                    {"label": "fmt", "description": ""},
                    {"label": "clippy", "description": "lints"}
                ],
                "multiSelect": true
            }
        ]
    })
}

#[test]
fn reads_the_questions_claude_code_puts() {
    let questions = questions_of("toolu_1", &input()).expect("questions");

    assert_eq!(questions.tool_id, "toolu_1");
    assert_eq!(questions.asked.len(), 2);
    let library = &questions.asked[0];
    assert_eq!(library.header, "Library");
    assert_eq!(library.text, "Which library should we use?");
    assert_eq!(library.details, "");
    assert!(!library.several);
    assert_eq!(library.choices[0].label, "chrono (Recommended)");
    assert_eq!(library.choices[0].hint, "the usual one");
    assert_eq!(library.choices[0].preview, "");
    assert_eq!(library.choices[1].preview, "use jiff::Zoned;");
    let checks = &questions.asked[1];
    assert!(checks.several);
    assert_eq!(checks.details, "Each check adds a minute.");
}

#[test]
fn keeps_a_question_without_choices_to_answer_in_words() {
    let input =
        json!({"questions": [{"question": "What name?", "header": "Name", "kind": "text"}]});

    let questions = questions_of("t", &input).expect("questions");

    assert_eq!(questions.asked[0].choices, Vec::new());
    assert_eq!(questions.asked[0].header, "Name");
}

#[test]
fn leaves_out_a_question_without_words_and_a_choice_without_a_label() {
    let input = json!({"questions": [
        {"question": "  ", "header": "Empty", "options": []},
        {"header": "Missing"},
        "not a question",
        {"question": "Kept?", "options": [{"label": ""}, {"description": "no label"}, {"label": "yes"}]}
    ]});

    let questions = questions_of("t", &input).expect("questions");

    assert_eq!(questions.asked.len(), 1);
    assert_eq!(questions.asked[0].text, "Kept?");
    assert_eq!(questions.asked[0].choices.len(), 1);
    assert_eq!(questions.asked[0].choices[0].label, "yes");
}

#[test]
fn reads_four_questions_and_eight_choices_at_most() {
    let options: Vec<Value> = (0..12)
        .map(|at| json!({"label": format!("o{at}")}))
        .collect();
    let questions: Vec<Value> = (0..7)
        .map(|at| json!({"question": format!("q{at}?"), "options": options}))
        .collect();

    let read = questions_of("t", &json!({ "questions": questions })).expect("questions");

    assert_eq!(read.asked.len(), 4);
    assert!(
        read.asked
            .iter()
            .all(|question| question.choices.len() == 8)
    );
    assert_eq!(read.asked[3].text, "q3?");
    assert_eq!(read.asked[0].choices[7].label, "o7");
}

#[test]
fn reads_nothing_without_a_question() {
    for input in [
        json!({}),
        json!({"questions": []}),
        json!({"questions": "Which?"}),
        json!({"questions": [{"header": "Lost"}]}),
        json!([1, 2]),
    ] {
        assert_eq!(questions_of("t", &input), None, "{input}");
    }
}

#[test]
fn offers_a_tool_definition_the_api_reads() {
    let definition: Value = serde_json::from_str(ASK_DEFINITION).expect("valid JSON");

    assert_eq!(definition["name"], ASK_TOOL);
    let question = &definition["input_schema"]["properties"]["questions"]["items"];
    assert_eq!(
        question["required"],
        json!(["question", "header", "options", "multiSelect"])
    );
    assert_eq!(question["properties"]["options"]["maxItems"], 4);
}

fn any_json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        ".{0,12}".prop_map(Value::String),
    ];
    leaf.prop_recursive(4, 48, 6, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..6).prop_map(Value::Array),
            prop::collection::btree_map(
                prop_oneof![
                    Just("questions".to_owned()),
                    Just("question".to_owned()),
                    Just("options".to_owned()),
                    Just("label".to_owned()),
                    Just("multiSelect".to_owned()),
                    ".{0,6}"
                ],
                inner,
                0..5
            )
            .prop_map(|map| Value::Object(map.into_iter().collect())),
        ]
    })
}

proptest! {
    #[test]
    fn reads_any_input_into_questions_that_can_be_shown(input in any_json()) {
        if let Some(questions) = questions_of("t", &input) {
            prop_assert!(!questions.asked.is_empty());
            prop_assert!(questions.asked.len() <= 4);
            for question in &questions.asked {
                prop_assert!(!question.text.trim().is_empty());
                prop_assert!(question.choices.len() <= 8);
                prop_assert!(question.choices.iter().all(|choice| !choice.label.trim().is_empty()));
            }
        }
    }
}
