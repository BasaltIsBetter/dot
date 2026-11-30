use std::borrow::Cow;

pub(crate) const NEW_LINE: char = '\n';

pub(crate) fn left_out(count: usize, what: &str) -> String {
    format!("[+{count} {what}]")
}

pub(crate) fn push_line(text: &mut String, line: &str) {
    text.push_str(line);
    text.push(NEW_LINE);
}

pub(crate) fn finish(mut text: String, original: &str) -> String {
    if !original.ends_with(NEW_LINE) && text.ends_with(NEW_LINE) {
        text.pop();
    }
    text
}

pub(crate) fn with_a_last_line<'a>(
    text: Cow<'a, str>,
    line: Option<String>,
    original: &str,
) -> Cow<'a, str> {
    let Some(line) = line else {
        return text;
    };
    let mut noted = text.into_owned();
    if !noted.is_empty() && !noted.ends_with(NEW_LINE) {
        noted.push(NEW_LINE);
    }
    noted.push_str(&line);
    if original.ends_with(NEW_LINE) {
        noted.push(NEW_LINE);
    }
    Cow::Owned(noted)
}

#[cfg(test)]
#[path = "../../../tests/dot-compact/note.rs"]
mod tests;
