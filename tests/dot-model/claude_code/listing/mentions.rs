use proptest::prelude::*;

use super::*;

fn named(text: &str) -> Vec<(Sigil, &str)> {
    mentions(text)
        .into_iter()
        .map(|mention| (mention.sigil, mention.name))
        .collect()
}

#[test]
fn finds_an_agent_and_a_skill_anywhere_in_the_prompt() {
    assert_eq!(
        named("@reviewer look at this, then /simplify it"),
        [(Sigil::At, "reviewer"), (Sigil::Slash, "simplify")]
    );
}

#[test]
fn gives_the_place_of_each_sigil() {
    let found = mentions("hey @reviewer\nand /simplify");

    assert_eq!(found[0].at, 4);
    assert_eq!(found[1].at, 18);
}

#[test]
fn keeps_inner_dots_colons_and_dashes() {
    assert_eq!(
        named("@figma:figma-use /m01-ownership @v1.2-agent"),
        [
            (Sigil::At, "figma:figma-use"),
            (Sigil::Slash, "m01-ownership"),
            (Sigil::At, "v1.2-agent"),
        ]
    );
}

#[test]
fn leaves_out_the_punctuation_that_ends_a_sentence() {
    assert_eq!(
        named("ask @reviewer. Then @planner: go, (@fixer) and \"@tester\""),
        [
            (Sigil::At, "reviewer"),
            (Sigil::At, "planner"),
            (Sigil::At, "fixer"),
            (Sigil::At, "tester"),
        ]
    );
}

#[test]
fn takes_no_address_and_no_path_for_a_mention() {
    assert_eq!(named("write to jules@example.com"), []);
    assert_eq!(named("read /usr/bin/env and src/main.rs"), []);
    assert_eq!(named("cd /tmp/ then ./run"), []);
}

#[test]
fn takes_the_last_folder_of_a_path_for_nothing_either() {
    assert_eq!(named("the file /etc/hosts"), []);
    assert_eq!(named("/etc"), [(Sigil::Slash, "etc")]);
}

#[test]
fn skips_code_spans_and_fenced_blocks() {
    let text = "use `@Override` here\n```java\n@reviewer\n/simplify\n```\nthen @planner";

    assert_eq!(named(text), [(Sigil::At, "planner")]);
}

#[test]
fn takes_nothing_between_backquotes_even_after_a_space() {
    assert_eq!(
        named("run `git log @reviewer /simplify` then @planner"),
        [(Sigil::At, "planner")]
    );
    assert_eq!(named("`a` @after"), [(Sigil::At, "after")]);
}

#[test]
fn needs_a_letter_a_digit_or_an_underscore_first() {
    assert_eq!(named("@ reviewer / simplify @-x /.hidden @:"), []);
    assert_eq!(
        named("@_private /2fa"),
        [(Sigil::At, "_private"), (Sigil::Slash, "2fa")]
    );
}

#[test]
fn refuses_a_name_longer_than_128_bytes() {
    let longest = "a".repeat(128);
    let too_long = "a".repeat(129);

    assert_eq!(
        named(&format!("@{longest}")),
        [(Sigil::At, longest.as_str())]
    );
    assert_eq!(named(&format!("@{too_long}")), []);
}

#[test]
fn reads_past_letters_that_take_several_bytes() {
    assert_eq!(
        named("café @reviewer — é /simplify"),
        [(Sigil::At, "reviewer"), (Sigil::Slash, "simplify")]
    );
}

#[test]
fn writes_an_agent_mention_and_a_skill_command_the_way_claude_code_reads_them() {
    let text = "@reviewer and @simplify, @alone";
    let rewrites = [(0, Rewrite::AgentMention), (14, Rewrite::SkillCommand)];

    assert_eq!(
        rewritten(text, &rewrites),
        "@agent-reviewer and /simplify, @alone"
    );
}

#[test]
fn rewrites_nothing_that_is_not_an_at_sign() {
    let text = "a /skill and @agent";

    assert_eq!(rewritten(text, &[(2, Rewrite::AgentMention)]), text);
    assert_eq!(rewritten(text, &[(99, Rewrite::SkillCommand)]), text);
    assert_eq!(rewritten(text, &[]), text);
}

#[test]
fn rewrites_after_letters_that_take_several_bytes() {
    let text = "été @reviewer";
    let at = text.find('@').unwrap();

    assert_eq!(
        rewritten(text, &[(at, Rewrite::AgentMention)]),
        "été @agent-reviewer"
    );
}

proptest! {
    #[test]
    fn never_panics_and_points_each_mention_at_its_sigil(text in "\\PC{0,200}") {
        for mention in mentions(&text) {
            let sigil = match mention.sigil {
                Sigil::At => '@',
                Sigil::Slash => '/',
            };
            prop_assert!(text[mention.at..].starts_with(sigil));
            prop_assert!(text[mention.at + 1..].starts_with(mention.name));
        }
    }

    #[test]
    fn changes_only_the_at_signs_it_is_told_to(text in "[ a-z@/.:\\n`-]{0,120}") {
        let rewrites: Vec<(usize, Rewrite)> = mentions(&text)
            .iter()
            .filter(|mention| mention.sigil == Sigil::At)
            .map(|mention| (mention.at, Rewrite::SkillCommand))
            .collect();
        let written = rewritten(&text, &rewrites);

        prop_assert_eq!(written.len(), text.len());
        let untouched: Vec<(usize, char)> = text
            .char_indices()
            .filter(|(index, _)| !rewrites.iter().any(|(at, _)| at == index))
            .collect();
        for (index, character) in untouched {
            prop_assert_eq!(written[index..].chars().next(), Some(character));
        }
    }
}
