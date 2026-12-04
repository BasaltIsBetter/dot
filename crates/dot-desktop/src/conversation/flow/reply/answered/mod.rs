use dot_api::{AnsweredQuestion, Text, Translator};

use crate::conversation::flow::reveal::revealed;

const QUESTION_MARK: &str = "? ";
const NUMBER_END: &str = ". ";
const ANSWER_GAP: &str = "  ";
const ANSWERS_GAP: &str = " · ";
const LABEL_END: &str = " ";
const LIST: &str = ", ";

pub(super) fn footnote(
    answers: &[AnsweredQuestion],
    translator: &impl Translator,
) -> Vec<(String, String)> {
    answers
        .iter()
        .map(|answer| {
            let header = revealed(&answer.header);
            let label = translator.with(Text::FootnoteLabel, &header);
            (format!("{label}{LABEL_END}"), said(answer, translator))
        })
        .collect()
}

pub(super) fn summed_up(answers: &[AnsweredQuestion], translator: &impl Translator) -> String {
    let said: Vec<String> = answers
        .iter()
        .enumerate()
        .map(|(at, answer)| {
            let header = revealed(&answer.header);
            let parts = said(answer, translator);
            format!("{}{NUMBER_END}{header}{ANSWER_GAP}{parts}", at + 1)
        })
        .collect();
    format!("{QUESTION_MARK}{}", said.join(ANSWERS_GAP))
}

fn said(answer: &AnsweredQuestion, translator: &impl Translator) -> String {
    let (open, close) = (
        translator.translate(Text::QuoteOpen),
        translator.translate(Text::QuoteClose),
    );
    let mut parts = answer.picked.clone();
    if !answer.own.is_empty() {
        parts.push(format!("{open}{}{close}", answer.own));
    }
    revealed(&parts.join(LIST))
}

#[cfg(test)]
#[path = "../../../../../../../tests/dot-desktop/conversation/flow/reply/answered/mod.rs"]
mod tests;
