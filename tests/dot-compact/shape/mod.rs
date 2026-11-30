use super::*;

const GIT_DIFF: &str = "diff --git a/src/lib.rs b/src/lib.rs\nindex 3b18e51..a9b2c1d 100644\n--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -1,4 +1,5 @@\n use std::io;\n+use std::fs;\n \n fn main() {\n-    old();\n+    new();\n@@ -20,1 +21,1 @@ fn tail() {\n-    a\n+    b\n\\ No newline at end of file\n";

#[test]
fn recognises_a_diff_by_a_hunk_whose_lines_are_all_there() {
    assert!(is_diff(GIT_DIFF));
    assert!(is_diff(
        "--- a\n+++ b\n@@ -1,3 +1,4 @@\n one\n two\n+new\n three\n"
    ));
    assert!(is_diff("@@ -0,0 +1 @@\n+first line\n"));
    assert!(is_diff("@@ -1,3 +1,3 @@\n one\n\n-old\n+new\n"));
}

#[test]
fn does_not_take_other_text_for_a_diff() {
    assert!(!is_diff("@@ not a hunk\nplain text\n"));
    assert!(!is_diff("@@ -1,3 never closed\n"));
    assert!(!is_diff("text with @@ in it\n"));
    assert!(!is_diff("see diff --git in the manual\n"));
    assert!(!is_diff("diff --git a/x b/x\nindex 1..2\n"));
    assert!(!is_diff(""));
}

#[test]
fn does_not_take_a_file_that_quotes_one_line_of_a_diff_for_a_diff() {
    let notes = "The tool printed:\n@@ -10,3 +10,4 @@\n    first indented line\n    second indented line\n    third indented line\n    fourth indented line\n";

    assert!(!is_diff(notes));
    assert!(!is_diff("@@ -1,3 +1,3 @@\n one\n two\n"));
    assert!(!is_diff("@@ -1 +1 @@\nsrc/a.rs:1:x\n"));
}

#[test]
fn reads_the_counts_of_a_hunk() {
    assert_eq!(
        Hunk::opened_by("@@ -1,12 +1,13 @@ fn main() {"),
        Some(Hunk { old: 12, new: 13 })
    );
    assert_eq!(
        Hunk::opened_by("@@ -5 +5 @@"),
        Some(Hunk { old: 1, new: 1 })
    );
    assert_eq!(Hunk::opened_by("@@ -0,0 +0,0 @@"), None);
    assert_eq!(Hunk::opened_by("@@ -a,1 +1 @@"), None);
    assert_eq!(Hunk::opened_by("@@@ -1,2 -1,2 +1,3 @@@"), None);
}

#[test]
fn counts_each_line_of_a_hunk_on_its_side() {
    let hunk = Hunk { old: 2, new: 2 };

    assert_eq!(hunk.after(" same"), Some(Hunk { old: 1, new: 1 }));
    assert_eq!(hunk.after(""), Some(Hunk { old: 1, new: 1 }));
    assert_eq!(hunk.after("-gone"), Some(Hunk { old: 1, new: 2 }));
    assert_eq!(hunk.after("+come"), Some(Hunk { old: 2, new: 1 }));
    assert_eq!(hunk.after("\\ No newline at end of file"), Some(hunk));
    assert_eq!(hunk.after("other"), None);
    assert_eq!(Hunk { old: 0, new: 1 }.after("-gone"), None);
    assert_eq!(Hunk { old: 1, new: 0 }.after(" same"), None);
}

#[test]
fn marks_only_the_lines_of_the_hunks_that_are_whole() {
    let lines: Vec<&str> = GIT_DIFF.lines().collect();

    let in_a_body = hunk_bodies(&lines);

    let marked: Vec<&str> = lines
        .iter()
        .zip(&in_a_body)
        .filter_map(|(line, &marked)| marked.then_some(*line))
        .collect();
    assert_eq!(
        marked,
        [
            " use std::io;",
            "+use std::fs;",
            " ",
            " fn main() {",
            "-    old();",
            "+    new();",
            "-    a",
            "+    b"
        ]
    );
    assert_eq!(hunk_bodies(&["@@ -1,2 +1,2 @@", " one"]), [false, false]);
}

#[test]
fn looks_for_the_start_of_a_hunk_from_one_at_sign_to_the_next() {
    assert!(may_hold_a_hunk("a@b @@ -1 +1 @@\n"));
    assert!(may_hold_a_hunk("@@ -"));
    assert!(!may_hold_a_hunk("mail@example.com @@ +1 @"));
    assert!(!may_hold_a_hunk("@@-1"));
    assert!(!may_hold_a_hunk(""));
}
