use proptest::prelude::*;

use super::*;

const ALPHABET: [char; 16] = [
    'a', 'b', ' ', '*', '_', '`', '~', '[', ']', '(', ')', '\\', '#', '|', '\n', 'é',
];

pub(in crate::markdown) fn marked(text: &str, looks: &[(usize, Look)]) -> String {
    let Some(&(first, _)) = looks.first() else {
        return text.to_owned();
    };
    let mut out = text[..first].to_owned();
    let ends = looks.iter().skip(1).map(|&(at, _)| at).chain([text.len()]);
    for (&(at, look), end) in looks.iter().zip(ends) {
        out.push_str(&tagged(&text[at..end], look));
    }
    out
}

fn tagged(piece: &str, look: Look) -> String {
    let mut tags = Vec::new();
    if look.style.face.is_bold() {
        tags.push("b".to_owned());
    }
    if look.style.face.is_italic() {
        tags.push("i".to_owned());
    }
    if look.style.ground {
        tags.push("code".to_owned());
    }
    if look.style.struck {
        tags.push("s".to_owned());
    }
    if look.recede > 0 {
        tags.push(format!("r{}", look.recede));
    }
    if tags.is_empty() {
        return piece.to_owned();
    }
    format!("<{}>{piece}</>", tags.join(" "))
}

fn pairs(looks: &[Styled]) -> Vec<(usize, Look)> {
    looks
        .iter()
        .map(|styled| (styled.offset(), styled.look))
        .collect()
}

fn read_whole(pieces: &[&str]) -> (String, Vec<(usize, Look)>) {
    let mut markdown = Markdown::default();
    let mut text = String::new();
    for piece in pieces {
        markdown.feed(piece, &mut text);
    }
    markdown.finish(&mut text);
    (text, pairs(markdown.looks()))
}

fn read(pieces: &[&str]) -> String {
    let (text, looks) = read_whole(pieces);
    marked(&text, &looks)
}

fn cut(text: &str, cuts: &[prop::sample::Index]) -> Vec<String> {
    let boundaries: Vec<usize> = text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .collect();
    let mut points: Vec<usize> = cuts
        .iter()
        .map(|cut| boundaries[cut.index(boundaries.len())])
        .collect();
    points.sort_unstable();
    points.dedup();
    let mut pieces = Vec::new();
    let mut start = 0;
    for point in points.into_iter().chain([text.len()]) {
        pieces.push(text[start..point].to_owned());
        start = point;
    }
    pieces
}

#[test]
fn passes_plain_lines_as_they_are() {
    let mut markdown = Markdown::default();
    let mut text = String::new();

    markdown.feed("one\ntwo\n", &mut text);

    assert_eq!(text, "one\ntwo\n");
    assert_eq!(markdown.looks(), []);
}

#[test]
fn makes_bold_what_arrives_in_pieces() {
    assert_eq!(read(&["a *", "*b*", "* c"]), "a <b>b</> c");
}

#[test]
fn turns_a_heading_bold_without_its_hashes() {
    assert_eq!(read(&["## Ti", "tle\nbody"]), "<b>Title\n</>body");
    assert_eq!(
        read(&["# The `wrap` module"]),
        "<b>The </><b code>wrap</><b> module</>"
    );
}

#[test]
fn keeps_a_hash_that_opens_no_heading() {
    assert_eq!(read(&["#tag here"]), "#tag here");
}

#[test]
fn hides_the_fences_of_a_block_and_inks_its_code() {
    assert_eq!(
        read(&["text\n```rust\nlet x = 1;\n```\nmore"]),
        "text\n<r1>let </>x <r2>= </>1<r2>;\n</>more"
    );
}

#[test]
fn hides_fences_that_arrive_in_pieces() {
    assert_eq!(
        read(&["``", "`py\nx = 1\n``", "`\nend"]),
        "x <r2>= </>1\nend"
    );
}

#[test]
fn reads_no_markdown_inside_a_block() {
    assert_eq!(
        read(&["```\n**kwargs**\n```\n"]),
        "<r2>**</>kwargs<r2>**\n</>"
    );
}

#[test]
fn keeps_the_rows_of_a_table_as_written() {
    assert_eq!(read(&["| **a** | `b` |\n"]), "| **a** | `b` |\n");
}

#[test]
fn writes_an_unclosed_bold_back_at_the_end_of_its_line() {
    let mut markdown = Markdown::default();
    let mut text = String::new();

    assert_eq!(markdown.feed("**kwargs here", &mut text), Some(0));
    assert_eq!(text, "kwargs here");
    assert_eq!(markdown.feed("\n", &mut text), Some(0));
    assert_eq!(text, "**kwargs here\n");
}

#[test]
fn says_where_the_text_first_changed() {
    let mut markdown = Markdown::default();
    let mut text = String::new();

    assert_eq!(markdown.feed("ab", &mut text), Some(0));
    assert_eq!(markdown.feed("c", &mut text), Some(2));
    assert_eq!(markdown.feed(" *", &mut text), Some(3));
    assert_eq!(markdown.feed("x*", &mut text), Some(4));
    assert_eq!(text, "abc x");
    assert_eq!(markdown.feed("", &mut text), None);
}

#[test]
fn changes_nothing_while_all_it_has_is_held() {
    let mut markdown = Markdown::default();
    let mut text = String::new();

    assert_eq!(markdown.feed("*", &mut text), None);
    assert_eq!(text, "");
}

#[test]
fn shows_a_link_once_its_address_has_arrived() {
    let mut markdown = Markdown::default();
    let mut text = String::new();

    markdown.feed("see [the ", &mut text);
    assert_eq!(text, "see ");
    markdown.feed("doc](ht", &mut text);
    assert_eq!(text, "see ");

    assert_eq!(
        read(&["see [the ", "doc](ht", "tp://x) now"]),
        "see the doc<r2> (http://x)</> now"
    );
}

#[test]
fn settles_a_line_too_long_to_wait_for_as_written() {
    let mut markdown = Markdown::default();
    let mut text = String::new();
    let line = format!("**{}", "a".repeat(5_000));

    markdown.feed(&line, &mut text);

    assert_eq!(text, line);
    assert_eq!(markdown.unsettled(), 0);
    assert_eq!(markdown.looks(), []);
}

#[test]
fn shows_the_spaces_a_line_starts_with_until_they_turn_out_hidden() {
    let mut markdown = Markdown::default();
    let mut text = String::new();
    markdown.feed("a\n", &mut text);

    assert_eq!(markdown.feed("  ", &mut text), Some(2));
    assert_eq!(text, "a\n  ");
    assert_eq!(markdown.feed("``", &mut text), Some(2));
    assert_eq!(text, "a\n");
    assert_eq!(markdown.feed("`rust\nlet\n", &mut text), Some(2));
    assert_eq!(text, "a\nlet\n");
}

#[test]
fn keeps_the_spaces_a_line_starts_with_once_it_says_what_it_is() {
    assert_eq!(read(&["  ", "  text"]), "    text");
    assert_eq!(read(&["  ", "# Title"]), "<b>Title</>");
}

#[test]
fn shows_what_it_held_once_finished() {
    let mut markdown = Markdown::default();
    let mut text = String::new();
    markdown.feed("a *", &mut text);
    assert_eq!(text, "a ");

    assert_eq!(markdown.finish(&mut text), Some(2));
    assert_eq!(text, "a *");
    assert_eq!(markdown.finish(&mut text), None);
}

#[test]
fn forgets_an_open_block_once_finished() {
    let mut markdown = Markdown::default();
    let mut text = String::new();
    markdown.feed("```\ncode", &mut text);
    markdown.finish(&mut text);

    markdown.feed("\n**b**", &mut text);
    markdown.finish(&mut text);

    assert_eq!(marked(&text, &pairs(markdown.looks())), "code\n<b>b</>");
}

#[test]
fn changes_the_look_only_where_it_changes() {
    let (text, looks) = read_whole(&["**a** **b**"]);

    assert_eq!(marked(&text, &looks), "<b>a</> <b>b</>");
    assert_eq!(looks.len(), 3);
}

#[test]
fn keeps_empty_lines() {
    assert_eq!(read(&["a\n\nb"]), "a\n\nb");
}

proptest! {
    #[test]
    fn shows_the_same_whatever_the_pieces(
        characters in prop::collection::vec(prop::sample::select(ALPHABET.to_vec()), 0..160),
        cuts in prop::collection::vec(any::<prop::sample::Index>(), 0..10),
    ) {
        let whole: String = characters.into_iter().collect();
        let pieces = cut(&whole, &cuts);
        let pieces: Vec<&str> = pieces.iter().map(String::as_str).collect();

        prop_assert_eq!(read_whole(&pieces), read_whole(&[whole.as_str()]));
    }

    #[test]
    fn keeps_its_looks_in_order_inside_the_text(
        whole in any::<String>(),
        cuts in prop::collection::vec(any::<prop::sample::Index>(), 0..10),
    ) {
        let pieces = cut(&whole, &cuts);
        let pieces: Vec<&str> = pieces.iter().map(String::as_str).collect();

        let (text, looks) = read_whole(&pieces);

        for pair in looks.windows(2) {
            prop_assert!(pair[0].0 < pair[1].0);
            prop_assert!(pair[0].1 != pair[1].1);
        }
        for &(at, _) in &looks {
            prop_assert!(at < text.len());
            prop_assert!(text.is_char_boundary(at));
        }
    }
}

#[test]
fn strikes_through_when_a_piece_ends_between_the_two_tildes() {
    let whole = read_whole(&["a ~~b~~ c"]);

    let cut = read_whole(&["a ~", "~b~~ c"]);

    assert_eq!(cut, whole);
    assert_eq!(marked(&cut.0, &cut.1), "a <s>b</> c");
}

#[test]
fn shows_a_lone_tilde_once_the_reply_ends() {
    let mut markdown = Markdown::default();
    let mut text = String::new();
    markdown.feed("a ~", &mut text);
    assert_eq!(text, "a ");

    markdown.finish(&mut text);

    assert_eq!(text, "a ~");
}
