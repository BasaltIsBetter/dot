use std::io::{self, Write};

use dot_api::{Decision, Questions, USER_REFUSED_THE_TOOL};
use serde::Serialize;
use serde_json::Value;

use crate::claude_code::NEW_LINE;
use crate::claude_code::control::ControlRequest;
use crate::question::answered_input;

const CONTROL_RESPONSE: &str = "control_response";
const DOT_DOES_NOT_HANDLE_THIS_REQUEST: &str = "Dot does not handle this request.";

#[derive(Serialize)]
struct ControlResponse<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    response: Body<'a>,
}

#[derive(Serialize)]
#[serde(tag = "subtype", rename_all = "snake_case")]
enum Body<'a> {
    Success {
        request_id: &'a Value,
        response: Answer<'a>,
    },
    Error {
        request_id: &'a Value,
        error: &'static str,
    },
}

#[derive(Serialize)]
#[serde(untagged)]
enum Answer<'a> {
    Verdict(Verdict<'a>),
    Served { mcp_response: &'a Value },
}

#[derive(Serialize)]
#[serde(tag = "behavior", rename_all = "snake_case")]
enum Verdict<'a> {
    Allow {
        #[serde(rename = "updatedInput")]
        updated_input: &'a Value,
    },
    Deny {
        message: &'a str,
        interrupt: bool,
    },
}

impl ControlRequest {
    pub(crate) fn answer(&self, decision: Option<Decision>, to: &mut impl Write) -> io::Result<()> {
        let message = match decision {
            Some(Decision::Allow) => None,
            Some(Decision::Deny) => Some(USER_REFUSED_THE_TOOL),
            None => {
                return Self::send(
                    Body::Error {
                        request_id: &self.request_id,
                        error: DOT_DOES_NOT_HANDLE_THIS_REQUEST,
                    },
                    to,
                );
            }
        };
        self.decide(message, to)
    }

    pub(crate) fn refuse(&self, message: &str, to: &mut impl Write) -> io::Result<()> {
        self.decide(Some(message), to)
    }

    pub(crate) fn answer_questions(
        &self,
        questions: &Questions,
        answers: &[dot_api::Answer],
        to: &mut impl Write,
    ) -> io::Result<()> {
        let answered = answered_input(&self.request.input, questions, answers);
        self.verdict(
            Verdict::Allow {
                updated_input: &answered,
            },
            to,
        )
    }

    pub(crate) fn serve(&self, response: &Value, to: &mut impl Write) -> io::Result<()> {
        Self::send(
            Body::Success {
                request_id: &self.request_id,
                response: Answer::Served {
                    mcp_response: response,
                },
            },
            to,
        )
    }

    fn decide(&self, refusal: Option<&str>, to: &mut impl Write) -> io::Result<()> {
        let verdict = match refusal {
            None => Verdict::Allow {
                updated_input: &self.request.input,
            },
            Some(message) => Verdict::Deny {
                message,
                interrupt: false,
            },
        };
        self.verdict(verdict, to)
    }

    fn verdict(&self, verdict: Verdict<'_>, to: &mut impl Write) -> io::Result<()> {
        Self::send(
            Body::Success {
                request_id: &self.request_id,
                response: Answer::Verdict(verdict),
            },
            to,
        )
    }

    fn send(response: Body<'_>, to: &mut impl Write) -> io::Result<()> {
        let mut line = serde_json::to_vec(&ControlResponse {
            kind: CONTROL_RESPONSE,
            response,
        })?;
        line.extend_from_slice(NEW_LINE);
        to.write_all(&line)?;
        to.flush()
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/control/response.rs"]
mod tests;
