use std::io::{self, Write};

use dot_api::{Answers, Decision, Questions, ReplyEvent, Toolbox};
use serde_json::Value;

use crate::claude_code::control::ControlRequest;
use crate::claude_code::listen::{Early, Incoming, Kept, Listener, NO_LONGER_ANSWERED};
use crate::claude_code::listing::Inbox;
use crate::claude_code::output::{Line, parse};
use crate::messages::Hands;
use crate::neighbours::{self, tool};
use crate::question::{
    QUESTIONS_CLOSED, QUESTIONS_UNREADABLE, answered_event, questions_of, result_text,
};

const AGENT_S_QUESTIONS: &str = "dot-agent-questions";

pub(super) struct Opened<'e, 'r, 'l, 'h, T> {
    pub(super) listener: &'e mut Listener<'l, 'h, T>,
    pub(super) early: &'e mut Early<'r>,
}

pub(super) fn answer<T: Toolbox>(
    hands: &Hands<'_, T>,
    request: &ControlRequest,
    (refused, on_event): (&mut Vec<String>, &mut dyn FnMut(ReplyEvent)),
    to: &mut impl Write,
) -> io::Result<()> {
    if let Some(message) = request.served_by_dot() {
        if let Some(asked) = tool::asked(message) {
            return request.serve(&asked_by_an_agent(hands, asked, on_event), to);
        }
        return request.serve(&tool::answer(message, hands.neighbours), to);
    }
    if let Some(questions) = request.questions() {
        return put(hands, request, &questions, (refused, on_event), to);
    }
    if request.uses_dot_s_tool() {
        return request.answer(Some(Decision::Allow), to);
    }
    let folder = hands.toolbox.folder();
    let written = request.written_file().zip(hands.neighbours);
    if let Some((path, neighbours)) = written
        && let Some(clash) = neighbours::clash(path, folder, neighbours)
    {
        return request.refuse(&clash, to);
    }

    let permission = request.permission(&*hands.toolbox);
    let decision = permission
        .as_ref()
        .map(|permission| hands.permissions.ask(permission, hands.cancellation));
    match (permission, decision, written) {
        (Some(permission), Some(Decision::Deny), _) => refused.push(permission.tool_id),
        (_, Some(Decision::Allow), Some((path, neighbours))) => {
            neighbours::wrote(path, folder, neighbours);
        }
        _ => {}
    }
    request.answer(decision, to)
}

fn asked_by_an_agent<T: Toolbox>(
    hands: &Hands<'_, T>,
    (id, arguments): (&Value, &Value),
    on_event: &mut dyn FnMut(ReplyEvent),
) -> Value {
    let Some(questions) = questions_of(AGENT_S_QUESTIONS, arguments) else {
        return tool::tool_result(id, QUESTIONS_UNREADABLE, true);
    };
    match hands
        .permissions
        .put_questions(&questions, hands.cancellation)
    {
        Answers::Given(answers) => {
            on_event(answered_event(&questions, &answers));
            tool::tool_result(id, &result_text(&questions, &answers), false)
        }
        Answers::Closed => tool::tool_result(id, QUESTIONS_CLOSED, true),
    }
}

fn put<T: Toolbox>(
    hands: &Hands<'_, T>,
    request: &ControlRequest,
    questions: &Questions,
    (refused, on_event): (&mut Vec<String>, &mut dyn FnMut(ReplyEvent)),
    to: &mut impl Write,
) -> io::Result<()> {
    match hands
        .permissions
        .put_questions(questions, hands.cancellation)
    {
        Answers::Given(answers) => {
            on_event(answered_event(questions, &answers));
            request.answer_questions(questions, &answers, to)
        }
        Answers::Closed => {
            refused.push(questions.tool_id.clone());
            request.refuse(QUESTIONS_CLOSED, to)
        }
    }
}

impl<T: Toolbox> Inbox for Opened<'_, '_, '_, '_, T> {
    fn send(&mut self, line: &[u8]) -> io::Result<()> {
        let stdin = self
            .listener
            .stdin
            .as_mut()
            .ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, NO_LONGER_ANSWERED))?;
        stdin.write_all(line)?;
        stdin.flush()
    }

    fn next_line(&mut self) -> Option<Vec<u8>> {
        self.early.next_line()
    }

    fn aside(&mut self, line: Vec<u8>) {
        let Ok(Line::Control(request)) = parse(&line) else {
            self.early.kept.push(Incoming::Line(Kept::new(line)));
            return;
        };
        if let Err(error) = self.listener.answer(&request, &mut Vec::new()) {
            tracing::warn!(%error, "Dot could not answer Claude Code before the prompt");
        }
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/listen/answer.rs"]
mod tests;
