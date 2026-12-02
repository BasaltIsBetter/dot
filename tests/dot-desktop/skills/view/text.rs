use std::borrow::Cow;

use dot_api::{Hue, Language};

use super::*;
use crate::skills::board::Context;
use crate::skills::stock::tests::read;
use crate::skills::stock::{Catalog, SessionSkills};

struct Words;

impl Translator for Words {
    fn translate(&self, text: Text) -> Cow<'_, str> {
        Cow::Borrowed(text.id())
    }
    fn count(&self, text: Text, count: u64) -> Cow<'_, str> {
        Cow::Owned(format!("{count} {}", text.id()))
    }
    fn use_language(&self, _language: Language) {}
    fn with(&self, text: Text, value: &str) -> Cow<'_, str> {
        Cow::Owned(format!("{}({value})", text.id()))
    }
}

fn facts(skills: &SessionSkills) -> Facts<'_> {
    Facts {
        skills,
        favorites: &[],
        context: Context {
            used: 147_000,
            base: 21_000,
            window: 1_000_000,
        },
        exchanges: 3,
        last_prompt: "why",
        busy: false,
        always: false,
        hue: Hue::Violet,
        sprites: true,
    }
}

fn joined(spans: &[Span]) -> String {
    spans.iter().map(|span| span.text.as_str()).collect()
}

#[test]
fn writes_tokens_whole_then_in_thousands_then_in_millions() {
    assert_eq!(tokens(0), "0");
    assert_eq!(tokens(999), "999");
    assert_eq!(tokens(1_000), "1k");
    assert_eq!(tokens(1_499), "1k");
    assert_eq!(tokens(1_500), "2k");
    assert_eq!(tokens(999_499), "999k");
    assert_eq!(tokens(1_000_000), "1.0M");
    assert_eq!(tokens(1_050_000), "1.1M");
}

#[test]
fn sums_up_what_the_loaded_skills_cost() {
    let mut skills = read(&[("a", 300), ("b", 20)]);
    skills.load("a");
    skills.load("b");

    assert_eq!(
        summary(&facts(&skills), &Words),
        "2 skills-loaded · skills-per-request(320)"
    );
}

#[test]
fn the_title_counts_the_catalog_once_it_is_read() {
    let skills = read(&[("a", 300)]);
    let unread = SessionSkills::new(None);

    assert!(joined(&title(&facts(&skills), &Words)).ends_with("1 skills-in-catalog"));
    assert!(!joined(&title(&facts(&unread), &Words)).contains("skills-in-catalog"));
}

#[test]
fn reads_out_the_context_used_and_dashes_while_it_is_unknown() {
    let skills = read(&[]);
    let mut unknown = facts(&skills);
    unknown.context.used = 0;

    let known = readout(&facts(&skills), (None, None, false), &Words);
    assert_eq!(known[0].text, "147k");
    assert!(joined(&known).contains("skills-used-of(1.0M)"));
    assert_eq!(
        readout(&unknown, (None, None, false), &Words)[0].text,
        "–––"
    );
}

#[test]
fn hints_what_a_click_does_to_each_block() {
    let mut skills = read(&[("rust-router", 300)]);
    skills.load("rust-router");
    let block = |part| Block {
        part,
        area: crate::skills::board::Area::default(),
        tokens: 1_200,
    };

    let system = joined(&readout(
        &facts(&skills),
        (Some(&block(Part::System)), None, false),
        &Words,
    ));
    let skill = joined(&readout(
        &facts(&skills),
        (Some(&block(Part::Skill(0))), None, false),
        &Words,
    ));
    let talk = joined(&readout(
        &facts(&skills),
        (Some(&block(Part::Conversation)), None, false),
        &Words,
    ));

    assert!(system.starts_with("skills-system · 1k skills-tokens · skills-always-there"));
    assert!(skill.starts_with("rust-router · 1k"));
    assert!(skill.ends_with("skills-click skills-or-drag-out-unloads"));
    assert!(talk.contains("3 skills-exchanges"));
    assert!(talk.ends_with("skills-drag-out skills-forgets-it-all"));
}

#[test]
fn says_what_letting_go_would_do() {
    let skills = read(&[("simplify", 70)]);
    let drag = |held, moved| Drag {
        held,
        from: [0.0, 0.0],
        moved,
    };
    let said = |drag: Drag, inside: bool, busy: bool| {
        let mut facts = facts(&skills);
        facts.busy = busy;
        joined(&readout(&facts, (None, Some(&drag), inside), &Words))
    };

    assert_eq!(
        said(
            drag(Held::Candidate("simplify".to_owned()), true),
            true,
            false
        ),
        "skills-drop-to-load(simplify) · +70"
    );
    assert_eq!(
        said(
            drag(Held::Candidate("simplify".to_owned()), true),
            false,
            false
        ),
        "skills-drag-into-map-to-load"
    );
    assert_eq!(
        said(
            drag(Held::Loaded("simplify".to_owned()), true),
            false,
            false
        ),
        "skills-drop-to-unload(simplify)"
    );
    assert!(
        said(drag(Held::Conversation, true), false, false)
            .starts_with("skills-drop-to-forget · 3 skills-exchanges · −126k")
    );
    assert!(said(drag(Held::Conversation, true), false, true).ends_with("skills-wait-to-forget"));
    assert_eq!(
        said(drag(Held::Loaded("simplify".to_owned()), true), true, false),
        ""
    );
    assert!(
        said(
            drag(Held::Candidate("simplify".to_owned()), false),
            true,
            false
        )
        .starts_with("147k")
    );
}

#[test]
fn dims_the_part_a_family_shares() {
    let catalog = Catalog::of(vec![
        crate::skills::stock::tests::skill("rust-router", 1),
        crate::skills::stock::tests::skill("rust-learner", 1),
    ]);
    let entry = catalog.entry("rust-router");

    let spans = name_spans(entry, "rust-router", [Ink::Faint, Ink::Full]);

    assert_eq!(
        spans
            .iter()
            .map(|span| (span.text.as_str(), span.ink))
            .collect::<Vec<_>>(),
        [("rust-", Ink::Faint), ("router", Ink::Full)]
    );
    assert_eq!(
        name_spans(None, "gone", [Ink::Faint, Ink::Full]),
        [Span::new("gone", Ink::Full)]
    );
}
