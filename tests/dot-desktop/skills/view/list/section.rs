use super::*;
use crate::skills::stock::tests::read;
use crate::skills::view::tests::facts;

#[test]
fn each_section_wears_its_colour() {
    let skills = read(&[]);
    let facts = facts(&skills);

    assert_eq!(section_color(Section::Favorites, &facts), FAVORITES_COLOR);
    assert_eq!(
        section_color(Section::Family(0), &facts),
        family_color(Some(0), facts.hue)
    );
    assert_eq!(
        section_color(Section::Others, &facts),
        family_color(None, facts.hue)
    );
}
