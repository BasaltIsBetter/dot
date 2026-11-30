const LONGEST_NAME: usize = 128;
const FENCES: [&str; 2] = ["```", "~~~"];
const CODE_SPAN: char = '`';
const AT: char = '@';
const SLASH: char = '/';
const ENDS_A_SENTENCE: [char; 3] = ['.', ':', '-'];
const OPENS_A_MENTION: [char; 4] = ['(', '[', '"', '\''];
pub(crate) const AGENT_PREFIX: &str = "agent-";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sigil {
    At,
    Slash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Mention<'a> {
    pub(crate) sigil: Sigil,
    pub(crate) name: &'a str,
    pub(crate) at: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rewrite {
    AgentMention,
    SkillCommand,
}

pub(crate) fn mentions(text: &str) -> Vec<Mention<'_>> {
    let mut found = Vec::new();
    let mut fenced = false;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let opens_or_closes = FENCES
            .iter()
            .any(|fence| line.trim_start().starts_with(fence));
        if opens_or_closes {
            fenced = !fenced;
        } else if !fenced {
            scan(line, offset, &mut found);
        }
        offset += line.len();
    }
    found
}

pub(crate) fn rewritten(text: &str, rewrites: &[(usize, Rewrite)]) -> String {
    let mut written = String::with_capacity(text.len() + rewrites.len() * AGENT_PREFIX.len());
    let mut copied = 0;
    for &(at, rewrite) in rewrites {
        let Some(before) = text.get(copied..at) else {
            continue;
        };
        if !text[at..].starts_with(AT) {
            continue;
        }
        written.push_str(before);
        match rewrite {
            Rewrite::AgentMention => {
                written.push(AT);
                written.push_str(AGENT_PREFIX);
            }
            Rewrite::SkillCommand => written.push(SLASH),
        }
        copied = at + AT.len_utf8();
    }
    written.push_str(&text[copied..]);
    written
}

fn scan<'a>(line: &'a str, offset: usize, found: &mut Vec<Mention<'a>>) {
    let mut in_code = false;
    let mut previous = None;
    for (index, character) in line.char_indices() {
        let may_open = previous
            .is_none_or(|before: char| before.is_whitespace() || OPENS_A_MENTION.contains(&before));
        previous = Some(character);
        if character == CODE_SPAN {
            in_code = !in_code;
        }
        let sigil = match character {
            AT => Sigil::At,
            SLASH => Sigil::Slash,
            _ => continue,
        };
        if in_code || !may_open {
            continue;
        }
        if let Some(name) = name_after(&line[index + character.len_utf8()..], sigil) {
            found.push(Mention {
                sigil,
                name,
                at: offset + index,
            });
        }
    }
}

fn name_after(rest: &str, sigil: Sigil) -> Option<&str> {
    let end = rest
        .find(|character: char| !is_in_a_name(character))
        .unwrap_or(rest.len());
    if sigil == Sigil::Slash && rest[end..].starts_with(SLASH) {
        return None;
    }
    let name = rest[..end].trim_end_matches(ENDS_A_SENTENCE);
    let starts_well = name
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric() || first == '_');
    (starts_well && name.len() <= LONGEST_NAME).then_some(name)
}

const fn is_in_a_name(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | ':' | '.')
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/listing/mentions.rs"]
mod tests;
