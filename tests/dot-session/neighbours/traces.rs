use super::*;

const ME: u64 = 0;
const OTHER: u64 = 1;
const THIRD: u64 = 2;
const TEN_MINUTES: Duration = Duration::from_secs(600);

fn file(name: &str) -> PathBuf {
    PathBuf::from(format!("/project/{name}"))
}

#[test]
fn follows_no_file_until_someone_writes_it() {
    let mut traces = Traces::default();
    let main = file("main.rs");

    traces.read(ME, &main);

    assert_eq!(traces.clash(OTHER, &main), None);
    assert_eq!(traces.files.len(), 0);
}

#[test]
fn a_change_made_after_my_last_read_clashes() {
    let mut traces = Traces::default();
    let main = file("main.rs");
    let now = Instant::now();
    traces.wrote(OTHER, &main, now);
    traces.read(ME, &main);
    let later = now + Duration::from_secs(40);

    traces.wrote(OTHER, &main, later);

    assert_eq!(traces.clash(ME, &main), Some((OTHER, later)));
}

#[test]
fn reading_again_after_the_change_clears_the_clash() {
    let mut traces = Traces::default();
    let main = file("main.rs");
    traces.wrote(OTHER, &main, Instant::now());

    traces.read(ME, &main);

    assert_eq!(traces.clash(ME, &main), None);
}

#[test]
fn a_file_never_seen_clashes_with_the_change_another_made() {
    let mut traces = Traces::default();
    let main = file("main.rs");
    let now = Instant::now();

    traces.wrote(OTHER, &main, now);

    assert_eq!(traces.clash(ME, &main), Some((OTHER, now)));
}

#[test]
fn my_own_changes_never_clash_with_me() {
    let mut traces = Traces::default();
    let main = file("main.rs");
    let now = Instant::now();

    traces.wrote(ME, &main, now);
    traces.wrote(ME, &main, now);

    assert_eq!(traces.clash(ME, &main), None);
    assert_eq!(traces.clash(OTHER, &main), Some((ME, now)));
}

#[test]
fn writing_counts_as_seeing_the_file() {
    let mut traces = Traces::default();
    let main = file("main.rs");
    let now = Instant::now();
    traces.wrote(OTHER, &main, now);

    traces.wrote(ME, &main, now);

    assert_eq!(traces.clash(ME, &main), None);
    assert_eq!(traces.clash(OTHER, &main), Some((ME, now)));
}

#[test]
fn names_the_latest_of_several_changes() {
    let mut traces = Traces::default();
    let main = file("main.rs");
    let now = Instant::now();
    let later = now + Duration::from_secs(5);

    traces.wrote(THIRD, &main, later);
    traces.wrote(OTHER, &main, now);

    assert_eq!(traces.clash(ME, &main), Some((OTHER, now)));
}

#[test]
fn lists_what_a_session_changed_lately_latest_first() {
    let mut traces = Traces::default();
    let now = Instant::now();
    traces.wrote(OTHER, &file("old.rs"), now);
    traces.wrote(OTHER, &file("a.rs"), now + TEN_MINUTES);
    traces.wrote(OTHER, &file("b.rs"), now + TEN_MINUTES);
    traces.wrote(ME, &file("mine.rs"), now + TEN_MINUTES);
    traces.read(OTHER, &file("mine.rs"));

    let changed = traces.changed_by(
        OTHER,
        now + TEN_MINUTES + Duration::from_secs(1),
        TEN_MINUTES,
    );

    assert_eq!(changed, [file("b.rs"), file("a.rs")]);
}

#[test]
fn keeps_a_change_exactly_as_old_as_the_window() {
    let mut traces = Traces::default();
    let now = Instant::now();
    traces.wrote(OTHER, &file("a.rs"), now);

    assert_eq!(
        traces
            .changed_by(OTHER, now + TEN_MINUTES, TEN_MINUTES)
            .len(),
        1
    );
    let later = now + TEN_MINUTES + Duration::from_nanos(1);
    assert_eq!(
        traces.changed_by(OTHER, later, TEN_MINUTES),
        [] as [&Path; 0]
    );
}

#[test]
fn forgets_the_least_recently_touched_file_beyond_its_bound() {
    let mut traces = Traces::default();
    let now = Instant::now();
    for number in 0..MOST_FILES {
        traces.wrote(OTHER, &file(&format!("{number}.rs")), now);
    }
    traces.read(ME, &file("0.rs"));

    traces.wrote(OTHER, &file("new.rs"), now);

    assert_eq!(traces.files.len(), MOST_FILES);
    assert!(traces.files.contains_key(&file("0.rs")));
    assert!(!traces.files.contains_key(&file("1.rs")));
    assert!(traces.files.contains_key(&file("new.rs")));
}

#[test]
fn a_file_read_after_another_was_written_is_forgotten_after_it() {
    let mut traces = Traces::default();
    let now = Instant::now();
    traces.wrote(OTHER, &file("a.rs"), now);
    traces.wrote(OTHER, &file("b.rs"), now);
    traces.read(ME, &file("a.rs"));
    for number in 2..MOST_FILES {
        traces.wrote(OTHER, &file(&format!("{number}.rs")), now);
    }

    traces.wrote(OTHER, &file("new.rs"), now);

    assert!(traces.files.contains_key(&file("a.rs")));
    assert!(!traces.files.contains_key(&file("b.rs")));
}
