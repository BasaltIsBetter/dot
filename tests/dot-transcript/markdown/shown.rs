use super::*;

const BOLD: Look = HEADING;

fn receding(levels: u8) -> Look {
    Look {
        recede: levels,
        ..Look::default()
    }
}

#[test]
fn heads_in_bold() {
    assert_eq!(HEADING.style.face, Face::Bold);
    assert_eq!(HEADING.recede, 0);
}

#[test]
fn reads_the_offset_where_a_look_starts() {
    let styled = Styled {
        start: 7,
        look: BOLD,
    };

    assert_eq!(styled.offset(), 7);
}

#[test]
fn notes_a_look_only_where_it_changes() {
    let mut looks = Looks::default();

    looks.set(0, Look::default());
    looks.set(2, BOLD);
    looks.set(3, BOLD);
    looks.set(5, Look::default());

    assert_eq!(
        looks.as_slice(),
        [
            Styled {
                start: 2,
                look: BOLD
            },
            Styled {
                start: 5,
                look: Look::default()
            },
        ]
    );
}

#[test]
fn replaces_the_looks_from_an_offset_on() {
    let mut looks = Looks::default();
    looks.set(2, BOLD);
    looks.set(5, Look::default());

    looks.replace_from(4, &[(0, BOLD), (2, receding(1))]);

    assert_eq!(
        looks.as_slice(),
        [
            Styled {
                start: 2,
                look: BOLD
            },
            Styled {
                start: 6,
                look: receding(1)
            },
        ]
    );
}

#[test]
fn forgets_the_looks_from_the_offset_on() {
    let mut looks = Looks::default();
    looks.set(4, BOLD);

    looks.replace_from(4, &[]);

    assert_eq!(looks.as_slice(), []);
}

#[test]
fn replaces_only_the_tail_that_changed() {
    let mut text = String::from("ab cd");

    assert_eq!(replace_tail(&mut text, 3, "cd"), None);
    assert_eq!(replace_tail(&mut text, 3, "cde"), Some(5));
    assert_eq!(text, "ab cde");
    assert_eq!(replace_tail(&mut text, 3, "**cd"), Some(3));
    assert_eq!(text, "ab **cd");
    assert_eq!(replace_tail(&mut text, 3, "**"), Some(5));
    assert_eq!(text, "ab **");
}

#[test]
fn replaces_on_a_character_boundary() {
    let mut text = String::from("éa");

    assert_eq!(replace_tail(&mut text, 0, "éb"), Some(2));
    assert_eq!(text, "éb");
}

#[test]
fn recedes_keywords_one_level_and_punctuation_two() {
    assert_eq!(
        code_looks("let x;", CodeLanguage::Rust),
        vec![(0, receding(1)), (4, receding(0)), (5, receding(2))]
    );
}

#[test]
fn gives_back_the_room_it_kept() {
    let mut looks = Looks(Vec::with_capacity(16));
    looks.set(1, BOLD);

    looks.shrink_to_fit();

    assert_eq!(looks.0.capacity(), 1);
}
