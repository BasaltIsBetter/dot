use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use super::*;

const PATIENCE: Duration = Duration::from_secs(5);
const POWER_SETTINGS: &str = "/usr/bin/pmset";
const IDLE_SLEEP_PREVENTED: &str = "PreventUserIdleSystemSleep";
const DISPLAY_SLEEP_PREVENTED: &str = "PreventUserIdleDisplaySleep";

fn assertions_of_this_process() -> Vec<String> {
    let listed = Command::new(POWER_SETTINGS)
        .args(["-g", "assertions"])
        .output()
        .unwrap();
    assert!(
        listed.status.success(),
        "pmset could not list the assertions"
    );
    let this_process = format!("pid {}(", std::process::id());
    String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter(|line| line.contains(&this_process) && line.contains(CLAUDE_IS_WORKING))
        .map(str::to_owned)
        .collect()
}

fn released_in_time() -> bool {
    let started = Instant::now();
    while started.elapsed() < PATIENCE {
        if assertions_of_this_process().is_empty() {
            return true;
        }
        thread::yield_now();
    }
    false
}

#[test]
fn keeps_the_mac_but_not_its_screen_awake_until_the_hold_is_dropped() {
    let held = thread::spawn(|| {
        let awake = SystemWakefulness.hold();
        let listed = assertions_of_this_process();
        drop(awake);
        listed
    })
    .join()
    .unwrap();

    assert_eq!(held.len(), 1, "{held:?}");
    assert!(held[0].contains(IDLE_SLEEP_PREVENTED), "{held:?}");
    assert!(!held[0].contains(DISPLAY_SLEEP_PREVENTED), "{held:?}");
    assert!(released_in_time(), "the Mac was still held awake");
}
