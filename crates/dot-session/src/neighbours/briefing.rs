use std::path::Path;
use std::time::{Duration, Instant};

use dot_api::AtWork;

use crate::neighbours::blanked;
use crate::neighbours::registry::Member;
use crate::neighbours::traces::Traces;

const ACTIVE_FOR: Duration = Duration::from_mins(10);
const MOST_AT_WORK: usize = 3;
const MOST_CHANGED: usize = 5;
const LONGEST_ASKED: usize = 80;
const CUT: char = '…';

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Told {
    id: u64,
    name: Option<String>,
    asked: Option<String>,
    changed: Vec<String>,
    more: usize,
}

impl Told {
    pub(crate) fn of(id: u64, at_work: &AtWork) -> Self {
        Self {
            id,
            name: at_work.name.clone(),
            asked: at_work.asked.clone(),
            changed: at_work.changed.clone(),
            more: at_work.more,
        }
    }
}

pub(crate) fn at_work(
    members: &[Member],
    traces: &Traces,
    me: &Member,
    now: Instant,
) -> Vec<(u64, AtWork)> {
    let Some(mine) = me.folder.as_deref() else {
        return Vec::new();
    };
    members
        .iter()
        .filter(|other| other.id != me.id && !other.left)
        .filter(|other| {
            other
                .folder
                .as_deref()
                .is_some_and(|theirs| overlap(mine, theirs))
        })
        .filter_map(|other| at_work_of(other, traces, mine, now).map(|found| (other.id, found)))
        .take(MOST_AT_WORK)
        .collect()
}

pub(crate) fn asked_of(prompt: &str) -> Option<String> {
    prompt
        .lines()
        .map(blanked)
        .find(|line| !line.trim().is_empty())
        .map(|line| cut(line.trim(), LONGEST_ASKED))
}

fn at_work_of(other: &Member, traces: &Traces, mine: &Path, now: Instant) -> Option<AtWork> {
    let inside: Vec<&Path> = traces
        .changed_by(other.id, now, ACTIVE_FOR)
        .into_iter()
        .filter_map(|file| file.strip_prefix(mine).ok())
        .collect();
    let lately = other
        .active_at
        .is_some_and(|at| now.saturating_duration_since(at) <= ACTIVE_FOR);
    if !other.answering && !lately && inside.is_empty() {
        return None;
    }
    let more = inside.len().saturating_sub(MOST_CHANGED);
    let changed = inside
        .iter()
        .take(MOST_CHANGED)
        .map(|file| file.to_string_lossy().into_owned())
        .collect();
    Some(AtWork {
        name: other.name.clone(),
        answering: other.answering,
        asked: other.asked.clone(),
        changed,
        more,
    })
}

fn overlap(first: &Path, second: &Path) -> bool {
    first.starts_with(second) || second.starts_with(first)
}

fn cut(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_owned();
    }
    let mut kept: String = text.chars().take(most - 1).collect();
    kept.push(CUT);
    kept
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/neighbours/briefing.rs"]
mod tests;
