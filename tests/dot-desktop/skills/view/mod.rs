use std::borrow::Cow;
use std::time::{Duration, Instant};

use dot_api::{Language, Skill};

use super::*;
use crate::canvas::Pane;
use crate::skills::board::tests::layout;
use crate::skills::stock::tests::read;

pub(crate) struct Words;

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

pub(crate) fn facts(skills: &SessionSkills) -> Facts<'_> {
    Facts {
        skills,
        favorites: &[],
        context: Context {
            used: 147_000,
            base: 21_000,
            window: 1_000_000,
        },
        exchanges: 3,
        last_prompt: "pourquoi la barre d'état saute quand je redimensionne ?",
        busy: false,
        always: false,
        hue: Hue::Violet,
        sprites: true,
    }
}

pub(crate) fn drawn(page: &SkillsPage, facts: &Facts<'_>, pointer: Option<[f32; 2]>) -> Scene {
    let layout = layout();
    let mut scene = Scene {
        layout,
        ..Scene::default()
    };
    let look = Look {
        translator: &Words,
        layout: &layout,
        pointer,
    };
    page.draw(&mut scene, facts, &look, Instant::now());
    scene
}

pub(crate) fn open() -> SkillsPage {
    let mut page = SkillsPage::default();
    page.open(Instant::now().checked_sub(Duration::from_secs(1)).unwrap());
    page
}

pub(crate) fn texts(scene: &Scene) -> Vec<String> {
    scene
        .panes
        .iter()
        .flat_map(|pane| &pane.lines)
        .map(|placed| {
            placed
                .line
                .spans
                .iter()
                .map(|span| span.text.as_str())
                .collect()
        })
        .collect()
}

fn conversation_pane() -> Pane {
    Pane {
        left: 0.0,
        size: crate::canvas::TextSize::Regular,
        top: 0.0,
        bottom: 10.0,
        lines: vec![dot_transcript::Placed {
            top: 0.0,
            line: dot_transcript::Line::new(
                0,
                vec![dot_transcript::Span::new(
                    "a reply",
                    dot_transcript::Ink::Full,
                )],
            ),
            clip: None,
        }],
    }
}

#[test]
fn a_closed_page_draws_nothing() {
    let skills = read(&[("simplify", 70)]);
    let layout = layout();
    let mut scene = Scene {
        layout,
        ..Scene::default()
    };
    scene.panes.push(conversation_pane());
    let look = Look {
        translator: &Words,
        layout: &layout,
        pointer: None,
    };

    SkillsPage::default().draw(&mut scene, &facts(&skills), &look, Instant::now());

    assert_eq!(texts(&scene), ["a reply"]);
    assert!(scene.marks.is_empty() && scene.grounds.is_empty());
}

#[test]
fn an_open_page_takes_the_conversation_s_place() {
    let skills = read(&[("simplify", 70)]);
    let layout = layout();
    let mut scene = Scene {
        layout,
        ..Scene::default()
    };
    scene.panes.push(conversation_pane());
    let look = Look {
        translator: &Words,
        layout: &layout,
        pointer: None,
    };

    open().draw(&mut scene, &facts(&skills), &look, Instant::now());

    assert!(!texts(&scene).contains(&"a reply".to_owned()));
    assert!(
        texts(&scene)
            .iter()
            .any(|text| text.contains("skills-title"))
    );
}

#[test]
fn a_page_opening_fades_the_conversation_away() {
    let skills = read(&[]);
    let layout = layout();
    let now = Instant::now();
    let mut page = SkillsPage::default();
    page.open(now);
    let mut scene = Scene {
        layout,
        ..Scene::default()
    };
    scene.panes.push(conversation_pane());
    let look = Look {
        translator: &Words,
        layout: &layout,
        pointer: None,
    };

    page.draw(
        &mut scene,
        &facts(&skills),
        &look,
        now + Duration::from_millis(30),
    );

    let reply = scene
        .panes
        .iter()
        .flat_map(|pane| &pane.lines)
        .find(|placed| placed.line.spans[0].text == "a reply")
        .unwrap();
    assert!(reply.line.alpha < u8::MAX && reply.line.alpha > 0);
    assert!(scene.animating);
}

#[test]
fn says_what_the_list_offers() {
    let read_skills = read(&[("simplify", 70)]);
    let none = read(&[]);
    let mut reading = SessionSkills::new(None);
    let mut failed = SessionSkills::new(None);
    failed.read(Err(Text::SkillsClaudeCodeSilent));
    let mut always = facts(&read_skills);
    always.always = true;

    assert_eq!(facts(&read_skills).offer(), Offer::Read);
    assert_eq!(facts(&none).offer(), Offer::Empty);
    assert_eq!(facts(&reading).offer(), Offer::Reading);
    assert_eq!(
        facts(&failed).offer(),
        Offer::Failed(Text::SkillsClaudeCodeSilent)
    );
    assert_eq!(always.offer(), Offer::Always);
    reading.read(Ok(vec![Skill {
        name: "a".to_owned(),
        description: String::new(),
        tokens: 1,
    }]));
    assert_eq!(facts(&reading).offer(), Offer::Read);
}

#[test]
fn each_offer_has_its_words() {
    assert_eq!(Offer::Reading.text(), Text::SkillsReading);
    assert_eq!(Offer::Read.text(), Text::SkillsReading);
    assert_eq!(
        Offer::Failed(Text::SkillsStopped).text(),
        Text::SkillsStopped
    );
    assert_eq!(Offer::Always.text(), Text::SkillsAlwaysListed);
    assert_eq!(Offer::Empty.text(), Text::SkillsNoneInstalled);
}

#[test]
fn every_skill_is_listed_when_the_setting_says_always() {
    let skills = read(&[("simplify", 70)]);
    let mut always = facts(&skills);
    always.always = true;

    let board = open().board(&layout(), &always);

    assert_eq!(board.candidates, Vec::new());
    assert!(texts(&drawn(&open(), &always, None)).contains(&"skills-always-listed".to_owned()));
}
