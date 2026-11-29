use std::io::{self, Write};

use dot_api::{Decision, Toolbox};

use crate::claude_code::control::ControlRequest;
use crate::messages::Hands;
use crate::neighbours::{self, tool};

pub(super) fn answer<T: Toolbox>(
    hands: &Hands<'_, T>,
    request: &ControlRequest,
    refused: &mut Vec<String>,
    to: &mut impl Write,
) -> io::Result<()> {
    if let Some(message) = request.served_by_dot() {
        return request.serve(&tool::answer(message, hands.neighbours), to);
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

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/listen/answer.rs"]
mod tests;
