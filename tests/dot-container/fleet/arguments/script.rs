use std::fs;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};

use super::*;
use crate::engine::tests::Scratch;

const PATIENCE: Duration = Duration::from_secs(10);
const SHELLS: [&str; 2] = ["/bin/sh", "/bin/dash"];
const FAKE_SLEEP: &str = r#"#!/bin/sh
echo "$1" >> "$ROUNDS"
[ "$(wc -l < "$ROUNDS")" -lt 600 ] || kill "$PPID"
"#;

struct Keeper {
    child: Child,
    rounds: PathBuf,
}

impl Keeper {
    fn start(shell: &str, scratch: &Scratch, looks: &str) -> Self {
        let bin = scratch.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        scratch.write("sleep", FAKE_SLEEP);
        let installed = dot_process::command("install")
            .args(["-m", "755"])
            .args([scratch.path().join("sleep"), bin.join("sleep")])
            .status()
            .unwrap();
        assert!(installed.success());
        let rounds = scratch.path().join("rounds");
        let path = format!("{}:/usr/bin:/bin", bin.display());
        let child = dot_process::command(shell)
            .args(["-c", &keeper(), "dot-agent-keeper"])
            .arg(scratch.path().join("proc"))
            .args(["7", looks])
            .env("PATH", path)
            .env("ROUNDS", &rounds)
            .spawn()
            .unwrap();
        Self { child, rounds }
    }

    fn rounds(&self) -> usize {
        fs::read_to_string(&self.rounds)
            .unwrap_or_default()
            .lines()
            .count()
    }

    fn until(&mut self, done: impl Fn(&mut Self) -> bool) {
        let started = Instant::now();
        while !done(self) && started.elapsed() < PATIENCE {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(done(self));
    }

    fn ended(&mut self) -> bool {
        self.child.try_wait().unwrap().is_some()
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        drop(dot_process::stop(&mut self.child));
    }
}

fn process(scratch: &Scratch, number: u32, parent: u32) {
    let folder = scratch.path().join("proc").join(number.to_string());
    fs::create_dir_all(&folder).unwrap();
    let status = format!("Name:\tsomething\nUmask:\t0022\nState:\tS (sleeping)\nPPid:\t{parent}\n");
    fs::write(folder.join("status"), status).unwrap();
}

fn shells() -> impl Iterator<Item = &'static str> {
    SHELLS.into_iter().filter(|shell| Path::new(shell).exists())
}

#[test]
fn keeps_the_container_while_someone_works_in_it_then_ends_it() {
    for shell in shells() {
        let scratch = Scratch::new("keeper-works");
        process(&scratch, 1, 0);
        process(&scratch, 2, 1);
        process(&scratch, 57, 0);
        let mut keeper = Keeper::start(shell, &scratch, "3");

        keeper.until(|keeper| keeper.rounds() >= 6);
        assert!(!keeper.ended(), "{shell}");
        let before = keeper.rounds();
        fs::remove_dir_all(scratch.path().join("proc/57")).unwrap();
        keeper.until(Keeper::ended);

        assert!(keeper.child.wait().unwrap().success(), "{shell}");
        assert!(keeper.rounds() >= before + 2, "{shell}");
        assert!(
            fs::read_to_string(&keeper.rounds)
                .unwrap()
                .lines()
                .all(|seconds| seconds == "7")
        );
    }
}

#[test]
fn the_first_process_of_the_container_works_in_it_for_nobody() {
    for shell in shells() {
        let scratch = Scratch::new("keeper-alone");
        process(&scratch, 1, 0);
        process(&scratch, 2, 1);
        let mut keeper = Keeper::start(shell, &scratch, "3");

        keeper.until(Keeper::ended);

        assert!(keeper.child.wait().unwrap().success(), "{shell}");
        assert_eq!(keeper.rounds(), 3, "{shell}");
    }
}

#[test]
fn a_process_gone_while_it_is_read_is_nobody() {
    for shell in shells() {
        let scratch = Scratch::new("keeper-gone");
        process(&scratch, 1, 0);
        fs::create_dir_all(scratch.path().join("proc/88")).unwrap();
        let mut keeper = Keeper::start(shell, &scratch, "2");

        keeper.until(Keeper::ended);

        assert!(keeper.child.wait().unwrap().success(), "{shell}");
        assert_eq!(keeper.rounds(), 2, "{shell}");
    }
}

#[test]
fn a_call_says_how_it_came_to_its_end() {
    assert_eq!(Ending::Finished.word(), "finished");
    assert_eq!(Ending::Abandoned.word(), "abandoned");
}
