use dot_api::{Message, SendError, Sent};

use crate::neighbours::blanked;
use crate::neighbours::registry::Member;

const MOST_WAITING: usize = 20;

pub(crate) fn send(
    members: &mut [Member],
    from: u64,
    (to, text): (&str, &str),
) -> Result<Sent, SendError> {
    let text = blanked(text.trim());
    if text.is_empty() {
        return Err(SendError::Empty);
    }
    if text.chars().count() > Message::LONGEST {
        return Err(SendError::TooLong);
    }
    let others: Vec<usize> = (0..members.len())
        .filter(|&index| members[index].id != from && !members[index].left)
        .collect();
    if others.is_empty() {
        return Err(SendError::Alone);
    }

    let to = to.trim();
    let writer = members
        .iter()
        .find(|member| member.id == from)
        .and_then(|member| member.name.clone());
    let is_shown_as = |index: &usize| {
        members[*index]
            .name
            .as_deref()
            .is_some_and(|name| same_name(name, to))
    };
    let found: Vec<usize> = others.iter().copied().filter(is_shown_as).collect();
    let index = match found.as_slice() {
        [index] => *index,
        [] if writer.as_deref().is_some_and(|mine| same_name(mine, to)) => {
            return Err(SendError::ToItself);
        }
        [] => {
            let names = others
                .iter()
                .filter_map(|&index| members[index].name.clone())
                .collect();
            return Err(SendError::Unknown { names });
        }
        _ => return Err(SendError::Ambiguous),
    };

    let recipient = &mut members[index];
    if recipient.waiting.len() >= MOST_WAITING {
        recipient.waiting.pop_front();
    }
    recipient.waiting.push_back(Message { from: writer, text });
    Ok(Sent {
        to: recipient.name.clone().unwrap_or_default(),
    })
}

fn same_name(name: &str, asked: &str) -> bool {
    name.trim().to_lowercase() == asked.to_lowercase()
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/neighbours/mailbox.rs"]
mod tests;
