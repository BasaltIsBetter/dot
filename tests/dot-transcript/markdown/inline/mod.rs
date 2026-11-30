use super::*;
use crate::markdown::inline::link::LONGEST_LINK;
use crate::markdown::shown::HEADING;
use crate::markdown::tests::marked;

fn closed(raw: &str) -> String {
    let decoded = decode(raw, None, false, Look::default());
    marked(&decoded.text, &decoded.looks)
}

fn open(raw: &str) -> (String, bool) {
    let decoded = decode(raw, None, true, Look::default());
    (marked(&decoded.text, &decoded.looks), decoded.settled)
}

fn after(before: char, raw: &str) -> String {
    let decoded = decode(raw, Some(before), false, Look::default());
    marked(&decoded.text, &decoded.looks)
}

#[test]
fn passes_plain_text_as_it_is() {
    assert_eq!(closed("plain words"), "plain words");
    assert_eq!(open("plain words"), ("plain words".to_owned(), true));
}

#[test]
fn makes_bold_between_double_stars_or_underscores() {
    assert_eq!(closed("a **b** c"), "a <b>b</> c");
    assert_eq!(closed("__b__ c"), "<b>b</> c");
}

#[test]
fn slants_between_single_stars_or_underscores() {
    assert_eq!(closed("an *idea*"), "an <i>idea</>");
    assert_eq!(closed("an _idea_"), "an <i>idea</>");
}

#[test]
fn makes_bold_and_slanted_between_triple_stars() {
    assert_eq!(closed("***x***"), "<b i>x</>");
}

#[test]
fn nests_emphasis_in_bold() {
    assert_eq!(closed("**a *b* c**"), "<b>a </><b i>b</><b> c</>");
}

#[test]
fn keeps_underscores_inside_words() {
    assert_eq!(closed("snake_case_name"), "snake_case_name");
    assert_eq!(closed("__init__.py"), "<b>init</>.py");
}

#[test]
fn keeps_stars_between_spaces() {
    assert_eq!(closed("2 * 3 * 4"), "2 * 3 * 4");
}

#[test]
fn keeps_what_never_closes() {
    assert_eq!(closed("**kwargs"), "**kwargs");
    assert_eq!(closed("a*"), "a*");
}

#[test]
fn follows_the_rule_of_three() {
    assert_eq!(closed("*foo**bar*"), "<i>foo**bar</>");
}

#[test]
fn pairs_past_a_search_that_failed() {
    assert_eq!(closed("*a**b* c**d"), "<i>a**b</> c**d");
}

#[test]
fn strikes_between_double_tildes_only() {
    assert_eq!(closed("~~gone~~ now"), "<s>gone</> now");
    assert_eq!(closed("~5 ms"), "~5 ms");
    assert_eq!(closed("~~~a~~~"), "~~~a~~~");
}

#[test]
fn sets_code_on_a_ground_without_its_backticks() {
    assert_eq!(closed("use `wrap()` here"), "use <code>wrap()</> here");
    assert_eq!(closed("``a ` b``"), "<code>a ` b</>");
    assert_eq!(closed("`**x**`"), "<code>**x**</>");
}

#[test]
fn strips_one_space_around_code_only_when_both_are_there() {
    assert_eq!(closed("`` `x` ``"), "<code>`x`</>");
    assert_eq!(closed("` x`"), "<code> x</>");
    assert_eq!(closed("`  `"), "<code>  </>");
}

#[test]
fn keeps_a_backtick_that_never_closes() {
    assert_eq!(closed("`open"), "`open");
    assert_eq!(closed("`` a ` b ` c"), "`` a <code>b</> c");
}

#[test]
fn shows_what_a_backslash_escapes() {
    assert_eq!(closed(r"\*not\*"), "*not*");
    assert_eq!(closed(r"a\b"), r"a\b");
    assert_eq!(closed(r"a\\*b*"), r"a\<i>b</>");
    assert_eq!(closed("a\\"), "a\\");
}

#[test]
fn shows_a_link_with_its_address_receding() {
    assert_eq!(
        closed("see [the doc](https://x.y/z) now"),
        "see the doc<r2> (https://x.y/z)</> now"
    );
    assert_eq!(closed("[**b**](u)"), "<b>b</><r2> (u)</>");
    assert_eq!(closed("**[x](u)**"), "<b>x</><b r2> (u)</>");
    assert_eq!(closed("[w](a_(b))"), "w<r2> (a_(b))</>");
    assert_eq!(closed(r"[a\]b](u)"), "a]b<r2> (u)</>");
}

#[test]
fn shows_a_link_whose_address_says_nothing_more_by_its_words() {
    assert_eq!(closed("[a](a)"), "a");
    assert_eq!(closed("[x]()"), "x");
}

#[test]
fn keeps_brackets_that_make_no_link() {
    assert_eq!(closed("[1] and"), "[1] and");
    assert_eq!(closed("[a b](u v)"), "[a b](u v)");
    assert_eq!(closed("[a] [b](u)"), "[a] b<r2> (u)</>");
    assert_eq!(closed("[open"), "[open");
}

#[test]
fn ends_a_link_at_its_first_bracket() {
    assert_eq!(closed("[a [b](u)](v)"), "a [b<r2> (u)</>](v)");
}

#[test]
fn takes_no_link_longer_than_it_waits_for() {
    let words = "a".repeat(LONGEST_LINK);
    let raw = format!("[{words}](u)");

    assert_eq!(closed(&raw), raw);
    assert_eq!(open(&format!("[{words}")), (format!("[{words}"), true));
    let shorter = "a".repeat(LONGEST_LINK - 5);
    assert_eq!(
        closed(&format!("[{shorter}](u)")),
        format!("{shorter}<r2> (u)</>")
    );
}

#[test]
fn shows_the_rest_of_an_opened_emphasis_while_it_is_open() {
    assert_eq!(open("a **b"), ("a <b>b</>".to_owned(), false));
    assert_eq!(open("~~a"), ("<s>a</>".to_owned(), false));
    assert_eq!(open("***a"), ("<b i>a</>".to_owned(), false));
    assert_eq!(open("****a"), ("*<b i>a</>".to_owned(), false));
}

#[test]
fn waits_for_what_follows_a_run_at_the_end() {
    assert_eq!(open("a *"), ("a ".to_owned(), false));
    assert_eq!(open("a **b**"), ("a <b>b</>".to_owned(), false));
    assert_eq!(open("a _b_"), ("a <i>b</>".to_owned(), false));
    assert_eq!(open("a **b** c"), ("a <b>b</> c".to_owned(), true));
}

#[test]
fn shows_code_while_it_is_open() {
    assert_eq!(open("use `wra"), ("use <code>wra</>".to_owned(), false));
    assert_eq!(open("use `"), ("use ".to_owned(), false));
    assert_eq!(open("`a`"), ("<code>a</>".to_owned(), false));
    assert_eq!(open("`a` b"), ("<code>a</> b".to_owned(), true));
}

#[test]
fn waits_for_the_whole_of_a_link() {
    assert_eq!(open("see [the d"), ("see ".to_owned(), false));
    assert_eq!(open("see [the doc]"), ("see ".to_owned(), false));
    assert_eq!(open("see [the doc](htt"), ("see ".to_owned(), false));
    assert_eq!(open("[x] y"), ("[x] y".to_owned(), true));
}

#[test]
fn waits_for_what_a_backslash_escapes() {
    assert_eq!(open("a \\"), ("a ".to_owned(), false));
}

#[test]
fn reads_the_character_before_what_it_decodes() {
    assert_eq!(after('a', "*b*"), "<i>b</>");
    assert_eq!(after('a', "_b_"), "_b_");
    assert_eq!(closed("_b_"), "<i>b</>");
}

#[test]
fn keeps_the_look_it_starts_from() {
    let decoded = decode("a **b**", None, false, HEADING);
    assert_eq!(marked(&decoded.text, &decoded.looks), "<b>a b</>");

    let receded = Look {
        recede: 1,
        ..Look::default()
    };
    let decoded = decode("[x](u)", None, false, receded);
    assert_eq!(marked(&decoded.text, &decoded.looks), "<r1>x</><r3> (u)</>");
}

#[test]
fn finds_an_opener_another_closer_could_not_take() {
    assert_eq!(closed("a**b c* d**"), "a<b>b c* d</>");
}

#[test]
fn keeps_each_delimiter_to_its_own_openers() {
    assert_eq!(closed("*a b_ c*"), "<i>a b_ c</>");
    assert_eq!(closed("**a b~~ c**"), "<b>a b~~ c</>");
}

#[test]
fn keeps_underscores_and_tildes_to_their_own_openers() {
    assert_eq!(closed("__a b~~ c__"), "<b>a b~~ c</>");
}
