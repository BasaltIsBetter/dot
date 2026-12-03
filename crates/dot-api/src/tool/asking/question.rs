use serde::{Deserialize, Serialize};

/// Questions Claude puts to the user in the middle of a reply, whose answers it reads before it
/// goes on: a few questions, each with a handful of choices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Questions {
    /// Identifier of the tool call that asks, as in
    /// [`ReplyEvent::ToolStarted`](crate::ReplyEvent::ToolStarted).
    pub tool_id: String,
    /// The questions, in the order Claude asked them.
    pub asked: Vec<Question>,
}

/// One of the [`Questions`] Claude asks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    /// A word or two that names the question, such as `Library`.
    pub header: String,
    /// The question itself, as Claude wrote it.
    pub text: String,
    /// What Claude explains under the question; empty when it explains nothing.
    pub details: String,
    /// The choices Claude offers, in its order; the user may also answer in their own words.
    pub choices: Vec<Choice>,
    /// Whether the user may pick several choices rather than one.
    pub several: bool,
}

/// A choice Claude offers for a [`Question`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    /// What the user picks: a few words.
    pub label: String,
    /// What picking it means or leads to; empty when Claude says nothing more.
    pub hint: String,
    /// A drawing, code or text that shows what the choice leads to, its lines one under the
    /// other; empty when there is none.
    pub preview: String,
}

/// The user's answers to [`Questions`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answers {
    /// The user answered every question, in the order they were asked.
    Given(Vec<Answer>),
    /// The user closed the questions to answer in their own words, or the reply stopped.
    Closed,
}

/// The user's answer to one [`Question`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    /// The choices picked, by their place among the question's choices, in that order.
    pub picked: Vec<usize>,
    /// What the user wrote in their own words; empty when they only picked.
    pub own: String,
}

/// A question the user answered, as the conversation shows it afterwards.
///
/// Kept in the journal of a session under the names its serialization gives: they stay the same
/// from one version of Dot to the next.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnsweredQuestion {
    /// The question's header.
    pub header: String,
    /// The labels of the choices picked, in the order of the question's choices.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub picked: Vec<String>,
    /// What the user wrote in their own words; empty when they only picked.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub own: String,
}

impl Question {
    /// Returns what `answer` says to this question, as the conversation shows it: the labels
    /// of the choices it picked, in the question's order, and the user's own words. A place
    /// that names no choice is left out.
    #[must_use]
    pub fn answered(&self, answer: &Answer) -> AnsweredQuestion {
        let picked = self
            .choices
            .iter()
            .enumerate()
            .filter(|(place, _)| answer.picked.contains(place))
            .map(|(_, choice)| choice.label.clone())
            .collect();
        AnsweredQuestion {
            header: self.header.clone(),
            picked,
            own: answer.own.clone(),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-api/tool/asking/question.rs"]
mod tests;
