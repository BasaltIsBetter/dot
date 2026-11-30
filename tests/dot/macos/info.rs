#![cfg(target_os = "macos")]

use std::path::{Path, PathBuf};
use std::process::Command;

const TRANSLATED: [&str; 3] = ["fr", "es", "pt-BR"];
const USAGE: &str = "UsageDescription";
const ASKED_BY_COMMANDS: [&str; 7] = [
    "NSAppleEventsUsageDescription",
    "NSDesktopFolderUsageDescription",
    "NSDocumentsFolderUsageDescription",
    "NSDownloadsFolderUsageDescription",
    "NSLocalNetworkUsageDescription",
    "NSNetworkVolumesUsageDescription",
    "NSRemovableVolumesUsageDescription",
];
const APPLE_EVENTS: &str = "com.apple.security.automation.apple-events";

fn macos_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("macos")
}

fn as_xml(file: &Path) -> String {
    let output = Command::new("plutil")
        .args(["-convert", "xml1", "-o", "-"])
        .arg(file)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}: {output:?}", file.display());
    String::from_utf8(output.stdout).unwrap()
}

fn keys_of(file: &Path) -> Vec<String> {
    let mut keys: Vec<String> = as_xml(file)
        .split("<key>")
        .skip(1)
        .filter_map(|rest| rest.split_once("</key>"))
        .map(|(key, _)| key.to_owned())
        .collect();
    keys.sort();
    keys
}

fn explanations() -> Vec<String> {
    keys_of(&macos_folder().join("Info.plist"))
        .into_iter()
        .filter(|key| key.ends_with(USAGE))
        .collect()
}

#[test]
fn explains_each_permission_a_command_of_claude_may_ask_for() {
    assert_eq!(explanations(), ASKED_BY_COMMANDS);
}

#[test]
fn translates_each_explanation_in_each_language_and_nothing_else() {
    for language in TRANSLATED {
        let strings = macos_folder().join(format!("{language}.lproj/InfoPlist.strings"));

        assert_eq!(keys_of(&strings), explanations(), "{language}");
    }
}

#[test]
fn may_ask_to_control_other_apps() {
    let entitlements = as_xml(&macos_folder().join("Dot.entitlements"));
    let after = entitlements
        .split_once(&format!("<key>{APPLE_EVENTS}</key>"))
        .map(|(_, after)| after.trim_start());

    assert!(after.is_some_and(|after| after.starts_with("<true/>")));
}
