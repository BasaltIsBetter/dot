//! Benches of how the sessions of a window meet: `cargo bench -p dot-session --bench neighbours`.

use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use criterion::{Criterion, criterion_group, criterion_main};
use dot_api::Neighbours;
use dot_session::{Neighbour, Neighbourhood};

const FILES: usize = 4_096;
const SESSIONS: usize = 4;
const PROJECT: &str = "/projects/dot";

fn file(number: usize) -> PathBuf {
    PathBuf::from(format!("{PROJECT}/src/{number}.rs"))
}

fn crowded() -> (Neighbourhood, Vec<Neighbour>) {
    let window = Neighbourhood::new();
    let sessions: Vec<Neighbour> = (1..=SESSIONS)
        .map(|number| {
            let session = window.join();
            session.shown_as(&format!("Session {number}"));
            session
        })
        .collect();
    let now = Instant::now();
    let folder = PathBuf::from(PROJECT);
    for number in 0..FILES {
        sessions[1 + number % (SESSIONS - 1)].wrote(&file(number), now);
    }
    for session in &sessions[1..] {
        session.begin(Some(&folder), "rework the chat API", now);
    }
    (window, sessions)
}

fn naming(criterion: &mut Criterion) {
    let window = Neighbourhood::new();
    let session = window.join();
    session.shown_as("Session 2");
    criterion.bench_function("neighbours/shown_as_unchanged", |bench| {
        bench.iter(|| session.shown_as(black_box("Session 2")));
    });
}

fn clashing(criterion: &mut Criterion) {
    let (_window, sessions) = crowded();
    let target = file(FILES / 2);
    criterion.bench_function("neighbours/clash_among_4096_files", |bench| {
        bench.iter(|| black_box(sessions[0].clash(black_box(&target), Instant::now())));
    });
}

fn beginning(criterion: &mut Criterion) {
    let (_window, sessions) = crowded();
    let folder = PathBuf::from(PROJECT);
    criterion.bench_function("neighbours/begin_among_4096_files", |bench| {
        bench.iter(|| {
            sessions[0].reset();
            black_box(sessions[0].begin(Some(&folder), black_box("go on"), Instant::now()))
        });
    });
}

fn writing(criterion: &mut Criterion) {
    let (_window, sessions) = crowded();
    let mut number = FILES;
    criterion.bench_function("neighbours/wrote_a_new_file_at_the_bound", |bench| {
        bench.iter(|| {
            number += 1;
            sessions[0].wrote(black_box(&file(number)), Instant::now());
        });
    });
}

criterion_group!(neighbours, naming, clashing, beginning, writing);
criterion_main!(neighbours);
