use std::collections::VecDeque;
use std::io::{BufReader, Write};
use std::path::Path;
use std::time::Duration;

use dot_api::{Carried, Happened, Record};
use dot_process::{Line, read_line};

use crate::archive::journal::{HEADER, JOURNAL, is_header, line_of, record_of};
use crate::private::{open_ordinary, write_whole};

pub(crate) const LARGEST_JOURNAL: usize = 32 * 1_024 * 1_024;
pub(crate) const LONGEST_RECORD: usize = 8 * 1_024 * 1_024;
const NEW_LINE: u8 = b'\n';

#[derive(Debug)]
struct Window {
    largest: usize,
    records: VecDeque<Held>,
    openers: VecDeque<u64>,
    pushed: u64,
    bytes: usize,
    carried: Option<Carried>,
    latest: Duration,
}

#[derive(Debug)]
struct Held {
    record: Record<'static>,
    size: usize,
    sequence: u64,
}

pub(crate) fn records_of(folder: &Path) -> Vec<Record<'static>> {
    records_within(folder, LARGEST_JOURNAL)
}

fn records_within(folder: &Path, largest: usize) -> Vec<Record<'static>> {
    let Some(file) = open_ordinary(&folder.join(JOURNAL)) else {
        return Vec::new();
    };
    let mut reader = BufReader::new(file);
    let mut line = Vec::new();
    let opened = read_line(&mut reader, &mut line, LONGEST_RECORD);
    if !matches!(opened, Ok(Some(Line::Whole))) || !is_header(&line) {
        return Vec::new();
    }

    let mut window = Window::new(largest);
    loop {
        match read_line(&mut reader, &mut line, LONGEST_RECORD) {
            Ok(Some(Line::Whole)) => {
                if let Some(record) = record_of(&line) {
                    window.push(record, line.len());
                }
            }
            Ok(Some(Line::Cut)) => {}
            Ok(None) | Err(_) => break,
        }
    }
    window.into_records(folder)
}

impl Window {
    const fn new(largest: usize) -> Self {
        Self {
            largest,
            records: VecDeque::new(),
            openers: VecDeque::new(),
            pushed: 0,
            bytes: 0,
            carried: None,
            latest: Duration::ZERO,
        }
    }

    fn push(&mut self, mut record: Record<'static>, size: usize) {
        record.at = record.at.max(self.latest);
        self.latest = record.at;
        let sequence = self.pushed;
        self.pushed += 1;
        if record.happened.opens_an_exchange() {
            self.openers.push_back(sequence);
        }
        self.records.push_back(Held {
            record,
            size,
            sequence,
        });
        self.bytes += size;
        while self.bytes > self.largest && self.carry_the_oldest() {}
    }

    fn carry_the_oldest(&mut self) -> bool {
        let Some(first) = self.records.front().map(|held| held.sequence) else {
            return false;
        };
        while self.openers.front().is_some_and(|&opener| opener < first) {
            self.openers.pop_front();
        }
        if let Some(next) = self.openers.iter().copied().find(|&opener| opener > first) {
            while self
                .records
                .front()
                .is_some_and(|held| held.sequence < next)
            {
                if let Some(held) = self.records.pop_front() {
                    self.carry(&held);
                }
            }
            return true;
        }
        let oldest = usize::from(self.openers.front() == Some(&first));
        if self.records.len() <= oldest + 1 {
            return false;
        }
        if let Some(held) = self.records.remove(oldest) {
            self.carry(&held);
        }
        true
    }

    fn carry(&mut self, held: &Held) {
        self.carried
            .get_or_insert_with(Carried::default)
            .add(&held.record.happened);
        self.bytes -= held.size;
    }

    fn into_records(self, folder: &Path) -> Vec<Record<'static>> {
        let mut records: Vec<Record<'static>> =
            self.records.into_iter().map(|held| held.record).collect();
        let Some(carried) = self.carried else {
            return records;
        };
        let at = records.first().map_or(self.latest, |first| first.at);
        records.insert(
            0,
            Record {
                at,
                happened: Happened::Carried(carried),
            },
        );
        if let Err(error) = write_whole(folder, JOURNAL, |file| write_journal(file, &records)) {
            tracing::warn!(%error, "a journal grown too large is read cut short, but not written so");
        }
        records
    }
}

fn write_journal(file: &mut dyn Write, records: &[Record<'_>]) -> std::io::Result<()> {
    file.write_all(HEADER)?;
    file.write_all(&[NEW_LINE])?;
    let mut line = Vec::new();
    for record in records {
        line_of(record, &mut line).map_err(|error| std::io::Error::other(error.0))?;
        file.write_all(&line)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../tests/dot-session/archive/shelf.rs"]
mod tests;
