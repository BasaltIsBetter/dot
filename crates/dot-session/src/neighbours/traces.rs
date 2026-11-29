use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MOST_FILES: usize = 4_096;

#[derive(Debug, Default)]
pub(crate) struct Traces {
    files: BTreeMap<PathBuf, Trace>,
    clock: u64,
}

#[derive(Debug, Default)]
struct Trace {
    marks: Vec<Mark>,
    touched: u64,
}

#[derive(Clone, Copy, Debug)]
struct Mark {
    member: u64,
    seen: u64,
    wrote: Option<Wrote>,
}

#[derive(Clone, Copy, Debug)]
struct Wrote {
    tick: u64,
    at: Instant,
}

impl Traces {
    pub(crate) fn read(&mut self, member: u64, file: &Path) {
        let Some(trace) = self.files.get_mut(file) else {
            return;
        };
        self.clock += 1;
        trace.mark(member).seen = self.clock;
        trace.touched = self.clock;
    }

    pub(crate) fn wrote(&mut self, member: u64, file: &Path, now: Instant) {
        self.clock += 1;
        let tick = self.clock;
        let trace = self.files.entry(file.to_path_buf()).or_default();
        let mark = trace.mark(member);
        mark.seen = tick;
        mark.wrote = Some(Wrote { tick, at: now });
        trace.touched = tick;
        if self.files.len() > MOST_FILES {
            self.forget_the_oldest();
        }
    }

    pub(crate) fn clash(&self, member: u64, file: &Path) -> Option<(u64, Instant)> {
        let trace = self.files.get(file)?;
        let seen = trace
            .marks
            .iter()
            .find(|mark| mark.member == member)
            .map_or(0, |mark| mark.seen);
        trace
            .marks
            .iter()
            .filter(|mark| mark.member != member)
            .filter_map(|mark| mark.wrote.map(|wrote| (mark.member, wrote)))
            .filter(|(_, wrote)| wrote.tick > seen)
            .max_by_key(|(_, wrote)| wrote.tick)
            .map(|(writer, wrote)| (writer, wrote.at))
    }

    pub(crate) fn changed_by(&self, member: u64, now: Instant, within: Duration) -> Vec<&Path> {
        let mut changed: Vec<(u64, &Path)> = self
            .files
            .iter()
            .filter_map(|(file, trace)| {
                let wrote = trace
                    .marks
                    .iter()
                    .find(|mark| mark.member == member)?
                    .wrote?;
                (now.saturating_duration_since(wrote.at) <= within)
                    .then_some((wrote.tick, file.as_path()))
            })
            .collect();
        changed.sort_unstable_by_key(|(tick, _)| Reverse(*tick));
        changed.into_iter().map(|(_, file)| file).collect()
    }

    fn forget_the_oldest(&mut self) {
        let oldest = self
            .files
            .iter()
            .min_by_key(|(_, trace)| trace.touched)
            .map(|(file, _)| file.clone());
        if let Some(oldest) = oldest {
            self.files.remove(&oldest);
        }
    }
}

impl Trace {
    fn mark(&mut self, member: u64) -> &mut Mark {
        if let Some(index) = self.marks.iter().position(|mark| mark.member == member) {
            return &mut self.marks[index];
        }
        self.marks.push(Mark {
            member,
            seen: 0,
            wrote: None,
        });
        let last = self.marks.len() - 1;
        &mut self.marks[last]
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/neighbours/traces.rs"]
mod tests;
