use super::*;

fn folders(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

#[test]
fn reads_back_what_it_wrote() {
    let kept = folders(&["/Users/me/code/dot", "/Volumes/Disk/work"]);

    assert_eq!(read(&written(&kept)), kept);
}

#[test]
fn writes_one_line_of_json() {
    let bytes = written(&folders(&["/a"]));

    assert_eq!(bytes, b"{\"folders\":[\"/a\"]}\n");
}

#[test]
fn trusts_none_from_a_file_that_is_not_json() {
    assert_eq!(read(b"{folders: [\"/a\"]"), Vec::<String>::new());
    assert_eq!(read(b""), Vec::<String>::new());
}

#[test]
fn trusts_none_from_json_of_another_shape() {
    assert_eq!(read(br#"{"folders": "/a"}"#), Vec::<String>::new());
    assert_eq!(read(br#"["/a"]"#), Vec::<String>::new());
    assert_eq!(read(br#"{"projects": ["/a"]}"#), Vec::<String>::new());
}

#[test]
fn skips_what_is_not_an_absolute_folder() {
    let read_back =
        read(br#"{"folders": ["relative/path", "", 7, null, "/kept", "/with\nbreak"]}"#);

    assert_eq!(read_back, folders(&["/kept"]));
}

#[test]
fn keeps_each_folder_once() {
    let read_back = read(br#"{"folders": ["/a", "/b", "/a"]}"#);

    assert_eq!(read_back, folders(&["/a", "/b"]));
}

#[test]
fn keeps_a_folder_of_the_longest_length_and_no_longer() {
    let longest = format!("/{}", "a".repeat(LONGEST_FOLDER - 1));
    let too_long = format!("/{}", "b".repeat(LONGEST_FOLDER));

    let read_back = read(&written(&[longest.clone(), too_long]));

    assert_eq!(read_back, vec![longest]);
}

#[test]
fn keeps_at_most_the_most_folders() {
    let many: Vec<String> = (0..=MOST_FOLDERS)
        .map(|index| format!("/{index}"))
        .collect();

    let read_back = read(&written(&many));

    assert_eq!(read_back.len(), MOST_FOLDERS);
    assert_eq!(read_back.last(), Some(&format!("/{}", MOST_FOLDERS - 1)));
}
