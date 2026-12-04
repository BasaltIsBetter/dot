use std::time::Duration;

use super::*;
use crate::code::tests::Words;
use crate::line::Band;
use crate::line::TextWidth;
use crate::transcript::history::Transcript;
use crate::transcript::view::tests::{LINE, TRAVEL, row_top, texts, view};
use crate::transcript::view::{View, lines};

fn footnoted(answers: &[(&str, &str)], columns: usize, now: Instant) -> Transcript {
    let mut transcript = Transcript::default();
    transcript.rewrap(TextWidth::new(columns), 0.0, now);
    transcript.append("lance l'audit", now);
    transcript.footnote(answers, now);
    transcript
}

fn shown(transcript: &Transcript, now: Instant) -> Vec<Placed> {
    let tall = View {
        band: Band {
            top: 100.0,
            bottom: 100.0 + 10.0 * LINE,
        },
        ..view(0.0)
    };
    lines(transcript, &tall, now, &Words)
}

#[test]
fn ends_the_prompt_with_a_star_and_lays_the_answers_under_its_first_letter() {
    let now = Instant::now();
    let transcript = footnoted(&[("Scope : ", "tests"), ("Depth : ", "deep")], 40, now);

    let placed = shown(&transcript, now + Duration::from_secs(2));

    assert_eq!(
        texts(&placed),
        vec![
            (row_top(0.0), 0, "› lance l'audit*".to_owned()),
            (row_top(1.0), 2, "* Scope : tests".to_owned()),
            (row_top(2.0), 4, "Depth : deep".to_owned()),
        ]
    );
}

#[test]
fn aligns_a_wrapped_answer_under_the_text_after_the_star() {
    let now = Instant::now();
    let transcript = footnoted(&[("Scope: ", "every crate of the workspace")], 14, now);

    let placed = shown(&transcript, now + Duration::from_secs(2));

    assert_eq!(
        texts(&placed)[1..],
        [
            (row_top(1.0), 2, "* Scope: every ".to_owned()),
            (row_top(2.0), 4, "crate of the ".to_owned()),
            (row_top(3.0), 4, "workspace".to_owned()),
        ]
    );
}

#[test]
fn inks_the_label_quieter_than_the_answer_and_the_star_quietest() {
    let now = Instant::now();
    let transcript = footnoted(&[("Scope : ", "tests")], 40, now);

    let placed = shown(&transcript, now + Duration::from_secs(2));

    let inks: Vec<(&str, Ink)> = placed[1]
        .line
        .spans
        .iter()
        .map(|span| (span.text.as_str(), span.ink))
        .collect();
    assert_eq!(
        inks,
        [
            ("* ", MARK_INK),
            ("Scope : ", Ink::Receding),
            ("tests", Ink::Rgb([0x9e, 0x9e, 0x9e]))
        ]
    );
    let star = placed[0].line.spans.last().unwrap();
    assert_eq!(
        (star.text.as_str(), star.ink, star.heat),
        ("*", MARK_INK, 0)
    );
}

#[test]
fn lights_the_star_of_the_prompt_live_then_cools_it_in_a_second_and_a_fifth() {
    let now = Instant::now();
    let transcript = footnoted(&[("Scope : ", "tests")], 40, now);

    let heat_at = |millis: u64| {
        let placed = shown(&transcript, now + Duration::from_millis(millis));
        placed[0].line.spans.last().unwrap().heat
    };

    assert_eq!(heat_at(0), u8::MAX);
    assert!(heat_at(600) > 0 && heat_at(600) < u8::MAX);
    assert_eq!(heat_at(1_200), 0);
}

#[test]
fn raises_the_answers_into_place_in_three_tenths_of_a_second() {
    let now = Instant::now();
    let transcript = footnoted(&[("Scope : ", "tests")], 40, now);

    let arriving = shown(&transcript, now);
    let settled = shown(&transcript, now + Duration::from_millis(300));

    let below = (row_top(1.0) + TRAVEL * LINE).round();
    assert_eq!((arriving[1].top, arriving[1].line.alpha), (below, 0));
    assert_eq!(
        (settled[1].top, settled[1].line.alpha),
        (row_top(1.0), u8::MAX)
    );
}

#[test]
fn marks_no_prompt_that_has_no_footnote() {
    let now = Instant::now();
    let mut transcript = Transcript::default();
    transcript.append("first", now);
    transcript.append("lance l'audit", now);
    transcript.footnote(&[("Scope : ", "tests")], now);

    let placed = shown(&transcript, now + Duration::from_secs(2));

    assert_eq!(texts(&placed)[0].2, "› first");
    assert_eq!(texts(&placed)[1].2, "› lance l'audit*");
}
