use dot_api::{Answer, Question, Questions, ReplyEvent};
use serde_json::{Map, Value};

const ANSWERS: &str = "answers";
const ANNOTATIONS: &str = "annotations";
const PREVIEW: &str = "preview";
const LIST_SEPARATOR: &str = ", ";
const QUOTE: char = '"';
const ANSWERED: &str = "Your questions have been answered: ";
const CONTINUE: &str = ". You can now continue with these answers in mind.";
const ANSWERED_IN_WORDS: &str = "The user answered: ";
const READ_CAREFULLY: &str = ". Read the answers carefully: they may ask for clarification, \
for changes, or that you do not go on; follow what they actually say.";

pub(crate) fn answered_event(questions: &Questions, answers: &[Answer]) -> ReplyEvent {
    ReplyEvent::Answered {
        id: questions.tool_id.clone(),
        answers: questions
            .asked
            .iter()
            .zip(answers)
            .map(|(question, answer)| question.answered(answer))
            .collect(),
    }
}

pub(crate) fn answered_input(input: &Value, questions: &Questions, answers: &[Answer]) -> Value {
    let mut updated = input.clone();
    let Some(fields) = updated.as_object_mut() else {
        return updated;
    };
    let mut given = Map::new();
    let mut annotations = Map::new();
    for (question, answer) in questions.asked.iter().zip(answers) {
        given.insert(question.text.clone(), Value::String(said(question, answer)));
        if let Some(preview) = preview_picked(question, answer) {
            let mut note = Map::new();
            note.insert(PREVIEW.to_owned(), Value::String(preview.to_owned()));
            annotations.insert(question.text.clone(), Value::Object(note));
        }
    }
    fields.insert(ANSWERS.to_owned(), Value::Object(given));
    if !annotations.is_empty() {
        fields.insert(ANNOTATIONS.to_owned(), Value::Object(annotations));
    }
    updated
}

pub(crate) fn result_text(questions: &Questions, answers: &[Answer]) -> String {
    let pairs: Vec<String> = questions
        .asked
        .iter()
        .zip(answers)
        .map(|(question, answer)| {
            let pair = format!("\"{}\"=\"{}\"", question.text, said(question, answer));
            match preview_picked(question, answer) {
                Some(preview) => format!("{pair} selected preview:\n{preview}"),
                None => pair,
            }
        })
        .collect();
    let pairs = pairs.join(LIST_SEPARATOR);
    let only_choices = answers
        .iter()
        .all(|answer| answer.own.trim().is_empty() && !answer.picked.is_empty());
    if only_choices {
        format!("{ANSWERED}{pairs}{CONTINUE}")
    } else {
        format!("{ANSWERED_IN_WORDS}{pairs}{READ_CAREFULLY}")
    }
}

fn said(question: &Question, answer: &Answer) -> String {
    let mut parts: Vec<&str> = question
        .choices
        .iter()
        .enumerate()
        .filter(|(place, _)| answer.picked.contains(place))
        .map(|(_, choice)| choice.label.as_str())
        .collect();
    let own = answer.own.trim();
    if !own.is_empty() {
        parts.push(own);
    }
    if let [only] = parts.as_slice()
        && !question.several
    {
        return (*only).to_owned();
    }
    parts
        .into_iter()
        .map(listed)
        .collect::<Vec<_>>()
        .join(LIST_SEPARATOR)
}

fn listed(part: &str) -> String {
    if part.contains(LIST_SEPARATOR) || part.contains(QUOTE) {
        return Value::String(part.to_owned()).to_string();
    }
    part.to_owned()
}

fn preview_picked<'q>(question: &'q Question, answer: &Answer) -> Option<&'q str> {
    let [place] = answer.picked.as_slice() else {
        return None;
    };
    let preview = question.choices.get(*place)?.preview.as_str();
    (!preview.is_empty()).then_some(preview)
}

#[cfg(test)]
#[path = "../../../../tests/dot-model/question/answer.rs"]
mod tests;
