use dot_api::{Answer, Choice, Question};

use super::*;
use crate::conversation::flow::tests::IdTranslator;

pub(super) const WIDTH: TextWidth = TextWidth::new(80);

pub(super) fn choice(label: &str) -> Choice {
    Choice {
        label: label.to_owned(),
        ..Choice::default()
    }
}

pub(super) fn question(header: &str, labels: &[&str], several: bool) -> Question {
    Question {
        header: header.to_owned(),
        text: format!("{header}?"),
        details: String::new(),
        choices: labels.iter().map(|label| choice(label)).collect(),
        several,
    }
}

pub(super) fn questions() -> Questions {
    Questions {
        tool_id: "toolu_q".to_owned(),
        asked: vec![
            question("Scope", &["src", "tests"], false),
            question("Checks", &["fmt", "clippy", "doc"], true),
        ],
    }
}

pub(super) fn inquiry(now: Instant) -> Inquiry {
    Inquiry::new(&questions(), WIDTH, now, &IdTranslator).expect("questions to put")
}

pub(super) fn later(now: Instant) -> Instant {
    now + ANSWER_GUARD
}

fn press(inquiry: &mut Inquiry, key: &Key, now: Instant) -> Option<Answers> {
    inquiry.key(key, None, ModifiersState::empty(), now)
}

fn named(inquiry: &mut Inquiry, key: NamedKey, now: Instant) -> Option<Answers> {
    press(inquiry, &Key::Named(key), now)
}

fn typed(inquiry: &mut Inquiry, text: &str, now: Instant) -> Option<Answers> {
    let key = Key::Character(text.into());
    inquiry.key(&key, Some(text), ModifiersState::empty(), now)
}

fn given(picked: &[usize], own: &str) -> Answer {
    Answer {
        picked: picked.to_vec(),
        own: own.to_owned(),
    }
}

#[test]
fn puts_nothing_without_a_question() {
    let empty = Questions {
        tool_id: "t".to_owned(),
        asked: Vec::new(),
    };

    assert!(Inquiry::new(&empty, WIDTH, Instant::now(), &IdTranslator).is_none());
}

#[test]
fn takes_no_key_in_the_moment_it_appears() {
    let now = Instant::now();
    let mut inquiry = inquiry(now);

    assert_eq!(named(&mut inquiry, NamedKey::Escape, now), None);
    assert_eq!(
        named(&mut inquiry, NamedKey::Escape, later(now)),
        Some(Answers::Closed)
    );
}

#[test]
fn a_single_choice_goes_on_to_the_next_question_and_the_last_answer_sends_all() {
    let now = Instant::now();
    let at = later(now);
    let mut inquiry = inquiry(now);

    assert_eq!(named(&mut inquiry, NamedKey::ArrowDown, at), None);
    assert_eq!(named(&mut inquiry, NamedKey::Enter, at), None);
    assert_eq!(inquiry.focus.question, 1);
    assert_eq!(inquiry.focus.option, 0);

    assert_eq!(named(&mut inquiry, NamedKey::Enter, at), None);
    assert_eq!(typed(&mut inquiry, "c", at), None);
    assert_eq!(inquiry.asked[1].picked, [0, 2]);
    named(&mut inquiry, NamedKey::ArrowDown, at);
    named(&mut inquiry, NamedKey::ArrowDown, at);
    assert!(inquiry.asked[1].is_next(inquiry.focus.option));

    let sent = named(&mut inquiry, NamedKey::Enter, at);

    assert_eq!(
        sent,
        Some(Answers::Given(vec![given(&[1], ""), given(&[0, 2], "")]))
    );
}

#[test]
fn a_letter_picks_its_choice_and_a_number_shows_its_question() {
    let now = Instant::now();
    let at = later(now);
    let mut inquiry = inquiry(now);

    assert_eq!(typed(&mut inquiry, "2", at), None);
    assert_eq!(inquiry.focus.question, 1);
    assert_eq!(typed(&mut inquiry, "B", at), None);
    assert_eq!(inquiry.asked[1].picked, [1]);
    assert_eq!(typed(&mut inquiry, "1", at), None);
    assert_eq!(typed(&mut inquiry, "z", at), None);
    assert_eq!(typed(&mut inquiry, "9", at), None);
    assert_eq!(inquiry.focus.question, 0);

    assert_eq!(
        typed(&mut inquiry, "a", at),
        Some(Answers::Given(vec![given(&[0], ""), given(&[1], "")]))
    );
}

#[test]
fn the_next_button_waits_for_a_choice() {
    let now = Instant::now();
    let at = later(now);
    let mut inquiry = inquiry(now);
    typed(&mut inquiry, "2", at);
    for _ in 0..5 {
        named(&mut inquiry, NamedKey::ArrowDown, at);
    }
    assert_eq!(inquiry.focus.option, 4);

    assert_eq!(named(&mut inquiry, NamedKey::Enter, at), None);
    assert_eq!(inquiry.focus.question, 1);

    named(&mut inquiry, NamedKey::ArrowUp, at);
    named(&mut inquiry, NamedKey::ArrowUp, at);
    named(&mut inquiry, NamedKey::Space, at);
    named(&mut inquiry, NamedKey::ArrowDown, at);
    named(&mut inquiry, NamedKey::ArrowDown, at);
    assert_eq!(named(&mut inquiry, NamedKey::Enter, at), None);
    assert_eq!(inquiry.focus.question, 0);
}

#[test]
fn answers_in_the_user_s_own_words() {
    let now = Instant::now();
    let at = later(now);
    let mut inquiry = inquiry(now);
    named(&mut inquiry, NamedKey::ArrowDown, at);
    named(&mut inquiry, NamedKey::Enter, at);
    typed(&mut inquiry, "1", at);
    named(&mut inquiry, NamedKey::ArrowDown, at);
    named(&mut inquiry, NamedKey::ArrowDown, at);
    assert!(inquiry.is_writing());
    assert_eq!(inquiry.asked[0].picked, [1]);

    assert_eq!(named(&mut inquiry, NamedKey::Enter, at), None);
    for text in ["a", "b", " ", "c"] {
        typed(&mut inquiry, text, at);
    }
    named(&mut inquiry, NamedKey::Backspace, at);
    inquiry.type_text("dé\nf");
    named(&mut inquiry, NamedKey::ArrowLeft, at);
    assert_eq!(inquiry.focus.question, 0);
    assert_eq!(inquiry.asked[0].own, "ab dé f");
    assert_eq!(inquiry.asked[0].picked, Vec::<usize>::new());

    assert_eq!(named(&mut inquiry, NamedKey::Enter, at), None);
    assert_eq!(inquiry.focus.question, 1);
}

#[test]
fn typing_letters_elsewhere_than_on_the_own_words_writes_nothing() {
    let now = Instant::now();
    let mut inquiry = inquiry(now);

    inquiry.type_text("abc");

    assert!(inquiry.asked.iter().all(|asked| asked.own.is_empty()));
}

#[test]
fn sending_too_early_shows_the_first_question_left_and_says_what_is_missing() {
    let now = Instant::now();
    let at = later(now);
    let mut inquiry = inquiry(now);
    typed(&mut inquiry, "2", at);
    named(&mut inquiry, NamedKey::Space, at);

    let command = ModifiersState::SUPER;
    let sent = inquiry.key(&Key::Named(NamedKey::Enter), None, command, at);

    assert_eq!(sent, None);
    assert_eq!(inquiry.focus.question, 0);
    assert!(inquiry.missing_shown);
}

#[test]
fn ignores_other_keys_held_with_command() {
    let now = Instant::now();
    let at = later(now);
    let mut inquiry = inquiry(now);

    let held = inquiry.key(
        &Key::Character("a".into()),
        Some("a"),
        ModifiersState::CONTROL,
        at,
    );

    assert_eq!(held, None);
    assert_eq!(inquiry.asked[0].picked, Vec::<usize>::new());
}

#[test]
fn tab_and_arrows_go_from_question_to_question_within_bounds() {
    let now = Instant::now();
    let at = later(now);
    let mut inquiry = inquiry(now);

    named(&mut inquiry, NamedKey::ArrowLeft, at);
    assert_eq!(inquiry.focus.question, 0);
    named(&mut inquiry, NamedKey::Tab, at);
    assert_eq!(inquiry.focus.question, 1);
    assert_eq!(inquiry.shown_at, at);
    named(&mut inquiry, NamedKey::ArrowRight, at);
    assert_eq!(inquiry.focus.question, 1);
    inquiry.key(&Key::Named(NamedKey::Tab), None, ModifiersState::SHIFT, at);
    assert_eq!(inquiry.focus.question, 0);
}

#[test]
fn takes_no_click_in_the_moment_it_appears() {
    let now = Instant::now();
    let single = Questions {
        tool_id: "toolu_q".to_owned(),
        asked: vec![question("Scope", &["src", "tests"], false)],
    };
    let mut inquiry = Inquiry::new(&single, WIDTH, now, &IdTranslator).expect("a question");
    let src = inquiry
        .laid
        .rows
        .iter()
        .position(|row| row.target == Some(Target::Option(0)))
        .expect("a row for the first choice");

    assert_eq!(inquiry.press(src, now), None);
    assert_eq!(inquiry.asked[0].picked, [] as [usize; 0]);
    assert!(inquiry.press(src, later(now)).is_some());
}

#[test]
fn a_click_on_a_choice_picks_it_and_on_an_answer_shows_its_question() {
    let now = Instant::now();
    let at = later(now);
    let mut inquiry = inquiry(now);
    let row_of = |inquiry: &Inquiry, target: Target| {
        inquiry
            .laid
            .rows
            .iter()
            .position(|row| row.target == Some(target))
            .expect("a row for the target")
    };

    let tests = row_of(&inquiry, Target::Option(1));
    assert_eq!(inquiry.press(tests, at), None);
    assert_eq!(inquiry.focus.question, 1);
    assert_eq!(inquiry.asked[0].picked, [1]);

    let answered = row_of(&inquiry, Target::Question(0));
    assert_eq!(inquiry.press(answered, at), None);
    assert_eq!(inquiry.focus.question, 0);
    assert_eq!(inquiry.press(usize::MAX, at), None);
}
