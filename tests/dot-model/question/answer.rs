use dot_api::Choice;
use serde_json::json;

use super::*;
use crate::question::questions_of;

fn choices(labels: &[&str]) -> Vec<Choice> {
    labels
        .iter()
        .map(|label| Choice {
            label: (*label).to_owned(),
            ..Choice::default()
        })
        .collect()
}

fn asking(questions: Vec<Question>) -> Questions {
    Questions {
        tool_id: "toolu_9".to_owned(),
        asked: questions,
    }
}

fn question(text: &str, labels: &[&str], several: bool) -> Question {
    Question {
        header: text.trim_end_matches('?').to_owned(),
        text: text.to_owned(),
        choices: choices(labels),
        several,
        ..Question::default()
    }
}

fn answer(picked: &[usize], own: &str) -> Answer {
    Answer {
        picked: picked.to_vec(),
        own: own.to_owned(),
    }
}

#[test]
fn says_a_single_choice_as_its_label_even_with_a_comma() {
    let question = question("Where?", &["here, now", "there"], false);

    assert_eq!(said(&question, &answer(&[0], "")), "here, now");
    assert_eq!(
        said(&question, &answer(&[], "  somewhere else ")),
        "somewhere else"
    );
}

#[test]
fn lists_several_choices_in_their_order_and_quotes_what_would_split_them() {
    let question = question("Which?", &["fmt", "clippy, pedantic", "say \"hi\""], true);

    let said = said(&question, &answer(&[2, 0, 1], "and doc"));

    assert_eq!(said, r#"fmt, "clippy, pedantic", "say \"hi\"", and doc"#);
}

#[test]
fn says_nothing_for_an_empty_answer() {
    assert_eq!(
        said(&question("Which?", &["a", "b"], true), &Answer::default()),
        ""
    );
}

#[test]
fn hands_claude_code_the_answers_under_each_question_with_the_rest_of_its_input() {
    let input = json!({
        "questions": [
            {"question": "Which library?", "header": "Library", "multiSelect": false,
             "options": [{"label": "chrono", "description": ""}, {"label": "jiff", "description": "", "preview": "use jiff;"}]},
            {"question": "Which checks?", "header": "Checks", "multiSelect": true,
             "options": [{"label": "fmt", "description": ""}, {"label": "clippy", "description": ""}]}
        ],
        "metadata": {"source": "x"}
    });
    let questions = questions_of("t", &input).expect("questions");
    let answers = [answer(&[1], ""), answer(&[0, 1], "doc")];

    let answered = answered_input(&input, &questions, &answers);

    assert_eq!(answered["questions"], input["questions"]);
    assert_eq!(answered["metadata"], input["metadata"]);
    assert_eq!(
        answered["answers"],
        json!({"Which library?": "jiff", "Which checks?": "fmt, clippy, doc"})
    );
    assert_eq!(
        answered["annotations"],
        json!({"Which library?": {"preview": "use jiff;"}})
    );
}

#[test]
fn adds_no_annotations_without_a_preview_picked() {
    let input = json!({"questions": [{"question": "Which?", "options": [{"label": "a"}, {"label": "b", "preview": "B"}]}]});
    let questions = questions_of("t", &input).expect("questions");

    for given in [answer(&[0], ""), answer(&[], "mine"), answer(&[0, 1], "")] {
        let answered = answered_input(&input, &questions, &[given]);

        assert!(answered.get("annotations").is_none(), "{answered}");
    }
}

#[test]
fn leaves_an_input_that_is_no_object_as_it_is() {
    let questions = asking(vec![question("Which?", &["a", "b"], false)]);

    assert_eq!(
        answered_input(&json!([1]), &questions, &[answer(&[0], "")]),
        json!([1])
    );
}

#[test]
fn tells_claude_its_questions_were_answered_when_every_answer_is_a_choice() {
    let questions = asking(vec![
        question("Which library?", &["chrono", "jiff"], false),
        question("Which checks?", &["fmt", "clippy"], true),
    ]);

    let text = result_text(&questions, &[answer(&[0], ""), answer(&[0, 1], "")]);

    assert_eq!(
        text,
        "Your questions have been answered: \"Which library?\"=\"chrono\", \"Which checks?\"=\"fmt, clippy\". You can now continue with these answers in mind."
    );
}

#[test]
fn asks_claude_to_read_carefully_what_the_user_wrote() {
    let questions = asking(vec![question("Which library?", &["chrono", "jiff"], false)]);

    let text = result_text(&questions, &[answer(&[], "neither, stop")]);

    assert!(text.starts_with(
        "The user answered: \"Which library?\"=\"neither, stop\". Read the answers carefully"
    ));
}

#[test]
fn shows_claude_the_preview_picked() {
    let mut library = question("Which library?", &["chrono", "jiff"], false);
    library.choices[1].preview = "use jiff::Zoned;".to_owned();

    let text = result_text(&asking(vec![library]), &[answer(&[1], "")]);

    assert!(text.contains("\"Which library?\"=\"jiff\" selected preview:\nuse jiff::Zoned;"));
}

#[test]
fn reports_the_answers_for_the_conversation_under_the_call() {
    let questions = asking(vec![
        question("Which library?", &["chrono", "jiff"], false),
        question("Which checks?", &["fmt", "clippy"], true),
    ]);

    let event = answered_event(&questions, &[answer(&[1], ""), answer(&[], "none")]);

    let ReplyEvent::Answered { id, answers } = event else {
        panic!("an answered event");
    };
    assert_eq!(id, "toolu_9");
    assert_eq!(answers[0].header, "Which library");
    assert_eq!(answers[0].picked, ["jiff"]);
    assert_eq!(answers[1].own, "none");
}
