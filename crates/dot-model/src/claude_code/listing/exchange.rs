use std::borrow::Cow;
use std::io;

use dot_api::Listing;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::claude_code::NEW_LINE;
use crate::claude_code::listing::hidden::hidden;
use crate::claude_code::listing::mentions::{Rewrite, mentions};
use crate::claude_code::listing::offered::Offered;
use crate::claude_code::listing::{Listings, Named, resolve};

const CONTROL_REQUEST: &str = "control_request";
const CONTROL_RESPONSE: &str = "control_response";
const SUCCESS: &str = "success";
const INITIALIZE: (&str, &str) = ("dot-listing-offered", "initialize");
const SKILLS_MENU: (&str, &str) = ("dot-listing-skills", "get_skills_dialog");
const APPLY_SETTINGS: (&str, &str) = ("dot-listing-hidden", "apply_flag_settings");

pub(crate) trait Inbox {
    fn send(&mut self, line: &[u8]) -> io::Result<()>;

    fn next_line(&mut self) -> Option<Vec<u8>>;

    fn aside(&mut self, line: Vec<u8>);
}

pub(crate) struct Opening<'a> {
    pub(crate) listings: Listings,
    pub(crate) named: &'a mut Named,
    pub(crate) describes: &'a dyn Fn(&str) -> bool,
}

#[derive(Debug, Default)]
pub(crate) struct Answered {
    pub(crate) rewrites: Vec<(usize, Rewrite)>,
    pub(crate) every_skill: Option<Offered>,
}

#[derive(Serialize)]
struct RequestLine<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    request_id: &'a str,
    request: Request<'a>,
}

#[derive(Serialize)]
struct Request<'a> {
    subtype: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    settings: Option<Value>,
}

#[derive(Debug, PartialEq)]
enum Heard {
    Answered(Value),
    Refused,
    SomethingElse,
}

#[derive(Deserialize)]
struct ResponseLine<'a> {
    #[serde(rename = "type", borrow)]
    kind: Cow<'a, str>,
    #[serde(default)]
    response: Option<Body<'a>>,
}

#[derive(Deserialize)]
struct Body<'a> {
    #[serde(borrow)]
    subtype: Cow<'a, str>,
    #[serde(default, borrow)]
    request_id: Option<Cow<'a, str>>,
    #[serde(default)]
    response: Value,
}

pub(crate) fn open(opening: Opening<'_>, typed: &str, inbox: &mut impl Inbox) -> Answered {
    let Opening {
        listings,
        named,
        describes,
    } = opening;
    let mentioned = mentions(typed);
    if !listings.hide_something() && mentioned.is_empty() {
        return Answered::default();
    }
    let Some(answer) = ask(inbox, INITIALIZE, None) else {
        tracing::warn!(
            "Claude Code did not say which skills and agents it has: Claude is told of all of them"
        );
        return Answered::default();
    };
    let mut offered = Offered::of_initialize(&answer);
    let mut knows_every_skill = false;
    if listings.skills == Listing::WhenNamed
        && let Some(menu) = ask(inbox, SKILLS_MENU, None)
    {
        offered.add_menu(&menu);
        knows_every_skill = true;
    }

    let rewrites = named.take(resolve(&mentioned, &offered, describes));
    let settings = hidden(listings, &offered, named);
    if let Some(settings) = settings
        && ask(inbox, APPLY_SETTINGS, Some(settings)).is_none()
    {
        tracing::warn!(
            "Claude Code did not take the settings that hide skills and agents: Claude is told of all of them"
        );
    }
    Answered {
        rewrites,
        every_skill: knows_every_skill.then_some(offered),
    }
}

pub(crate) fn ask(
    inbox: &mut impl Inbox,
    (id, subtype): (&str, &str),
    settings: Option<Value>,
) -> Option<Value> {
    let asked = RequestLine {
        kind: CONTROL_REQUEST,
        request_id: id,
        request: Request { subtype, settings },
    };
    let mut line = serde_json::to_vec(&asked).ok()?;
    line.extend_from_slice(NEW_LINE);
    if let Err(error) = inbox.send(&line) {
        tracing::warn!(%error, "Dot could not ask Claude Code which skills and agents it has");
        return None;
    }
    while let Some(line) = inbox.next_line() {
        match heard(&line, id) {
            Heard::Answered(answer) => return Some(answer),
            Heard::Refused => return None,
            Heard::SomethingElse => inbox.aside(line),
        }
    }
    None
}

fn heard(line: &[u8], id: &str) -> Heard {
    let Ok(read) = serde_json::from_slice::<ResponseLine<'_>>(line) else {
        return Heard::SomethingElse;
    };
    if read.kind != CONTROL_RESPONSE {
        return Heard::SomethingElse;
    }
    let Some(body) = read.response else {
        return Heard::SomethingElse;
    };
    if body.request_id.as_deref() != Some(id) {
        return Heard::SomethingElse;
    }
    if body.subtype == SUCCESS {
        Heard::Answered(body.response)
    } else {
        Heard::Refused
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-model/claude_code/listing/exchange.rs"]
mod tests;
