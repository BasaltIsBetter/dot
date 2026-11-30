use super::*;

#[test]
fn tells_whether_a_face_is_bold() {
    assert!(!Face::Regular.is_bold());
    assert!(Face::Bold.is_bold());
    assert!(!Face::Italic.is_bold());
    assert!(Face::BoldItalic.is_bold());
}

#[test]
fn tells_whether_a_face_is_slanted() {
    assert!(!Face::Regular.is_italic());
    assert!(!Face::Bold.is_italic());
    assert!(Face::Italic.is_italic());
    assert!(Face::BoldItalic.is_italic());
}

#[test]
fn makes_the_face_of_a_weight_and_a_slant() {
    assert_eq!(Face::of(false, false), Face::Regular);
    assert_eq!(Face::of(true, false), Face::Bold);
    assert_eq!(Face::of(false, true), Face::Italic);
    assert_eq!(Face::of(true, true), Face::BoldItalic);
}

#[test]
fn sets_text_regular_and_bare_by_default() {
    let style = Style::default();

    assert_eq!(style.face, Face::Regular);
    assert!(!style.ground && !style.struck);
}
