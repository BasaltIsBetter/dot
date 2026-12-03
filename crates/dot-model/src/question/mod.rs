mod answer;

use dot_api::{Choice, Question, Questions};
use serde_json::Value;

pub(crate) use self::answer::{answered_event, answered_input, result_text};

pub(crate) const ASK_USER_QUESTION: &str = "AskUserQuestion";
pub(crate) const ASK_TOOL: &str = "ask_user_question";
pub(crate) const QUESTIONS_CLOSED: &str = "The user closed your questions without answering \
them: they will answer in their own words. Stop here and wait for their next message; do not go \
on with the task until then.";
pub(crate) const QUESTIONS_UNREADABLE: &str = "Dot could not read these questions: give each \
one a question, a short header and two to four options, each with a label.";
pub(crate) const ASK_DEFINITION: &str = r#"{"name":"ask_user_question","description":"Puts one to four multiple-choice questions to the user and waits for their answers. When you are about to stop and wait for the user's decision, use it rather than a question in plain text. The user may always answer a question in their own words, so do not add an Other option. If you recommend an option, make it the first one and add (Recommended) at the end of its label.","input_schema":{"type":"object","properties":{"questions":{"type":"array","minItems":1,"maxItems":4,"description":"The questions, most important first.","items":{"type":"object","properties":{"question":{"type":"string","description":"The complete question, clear and specific, ending with a question mark."},"header":{"type":"string","description":"A very short name for the question, 12 characters at most, such as Library or Approach."},"options":{"type":"array","minItems":2,"maxItems":4,"description":"Two to four distinct choices, mutually exclusive unless multiSelect is true.","items":{"type":"object","properties":{"label":{"type":"string","description":"What the user picks: one to five words."},"description":{"type":"string","description":"What choosing it means or leads to."},"preview":{"type":"string","description":"Optional mockup, code or text showing what the choice leads to, shown while the user looks at this choice."}},"required":["label","description"],"additionalProperties":false}},"multiSelect":{"type":"boolean","description":"Whether the user may pick several options."}},"required":["question","header","options","multiSelect"],"additionalProperties":false}}},"required":["questions"],"additionalProperties":false}}"#;

const MOST_QUESTIONS: usize = 4;
const MOST_CHOICES: usize = 8;
const QUESTIONS: &str = "questions";
const QUESTION: &str = "question";
const HEADER: &str = "header";
const DETAILS: &str = "description";
const OPTIONS: &str = "options";
const SEVERAL: &str = "multiSelect";
const LABEL: &str = "label";
const HINT: &str = "description";
const PREVIEW: &str = "preview";

pub(crate) fn questions_of(tool_id: &str, input: &Value) -> Option<Questions> {
    let asked: Vec<Question> = input
        .get(QUESTIONS)?
        .as_array()?
        .iter()
        .take(MOST_QUESTIONS)
        .filter_map(question_of)
        .collect();
    (!asked.is_empty()).then(|| Questions {
        tool_id: tool_id.to_owned(),
        asked,
    })
}

fn question_of(value: &Value) -> Option<Question> {
    let text = value.get(QUESTION)?.as_str()?;
    if text.trim().is_empty() {
        return None;
    }
    let choices = value
        .get(OPTIONS)
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |options| {
            options
                .iter()
                .take(MOST_CHOICES)
                .filter_map(choice_of)
                .collect()
        });
    Some(Question {
        header: text_of(value, HEADER),
        text: text.to_owned(),
        details: text_of(value, DETAILS),
        choices,
        several: value.get(SEVERAL).and_then(Value::as_bool) == Some(true),
    })
}

fn choice_of(value: &Value) -> Option<Choice> {
    let label = value.get(LABEL)?.as_str()?;
    if label.trim().is_empty() {
        return None;
    }
    Some(Choice {
        label: label.to_owned(),
        hint: text_of(value, HINT),
        preview: text_of(value, PREVIEW),
    })
}

fn text_of(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[cfg(test)]
#[path = "../../../../tests/dot-model/question/mod.rs"]
mod tests;
