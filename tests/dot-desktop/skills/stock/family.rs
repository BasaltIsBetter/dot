use super::*;

#[test]
fn a_family_is_the_namespace_or_the_word_before_the_first_dash() {
    assert_eq!(stem_of("m06-error-handling"), Some("m"));
    assert_eq!(stem_of("rust-router"), Some("rust"));
    assert_eq!(stem_of("figma:figma-use"), Some("figma"));
    assert_eq!(stem_of("anthropic-skills:pdf"), Some("anthropic-skills"));
}

#[test]
fn a_name_without_a_stem_has_no_family() {
    for name in ["simplify", ":pdf", "-router", "12-router", ""] {
        assert_eq!(stem_of(name), None, "{name}");
    }
}

#[test]
fn the_shared_part_runs_to_the_namespace_or_the_first_dash() {
    assert_eq!(shared_part("m06-error-handling"), 4);
    assert_eq!(shared_part("figma:figma-use"), 6);
    assert_eq!(shared_part("été-x"), 4);
    assert_eq!(shared_part("simplify"), 0);
}

#[test]
fn the_shared_part_always_leaves_a_name_of_its_own() {
    assert_eq!(shared_part("m-"), 0);
    assert_eq!(shared_part("figma:"), 0);
    assert_eq!(shared_part("m-x"), 2);
    assert_eq!(shared_part("été-é"), 4);
}

#[test]
fn families_need_two_members_and_go_from_the_largest() {
    let names = [
        "rust-router",
        "rust-learner",
        "m01-ownership",
        "m02-resource",
        "m03-mutability",
        "domain-web",
        "simplify",
        "beet-dev",
        "anthropic-skills:pdf",
        "anthropic-skills:docx",
    ];

    assert_eq!(
        families_of(names.into_iter()),
        ["m", "anthropic-skills", "rust"]
    );
}

#[test]
fn families_take_the_palette_but_the_live_colour_red_and_amber() {
    let colors: Vec<[u8; 3]> = (0..5)
        .map(|index| family_color(Some(index), Hue::Violet))
        .collect();

    assert_eq!(
        colors,
        [Hue::Blue, Hue::Cyan, Hue::Pink, Hue::Green, Hue::Orange].map(Hue::rgb)
    );
    assert_eq!(family_color(Some(0), Hue::Blue), Hue::Cyan.rgb());
    assert_eq!(family_color(Some(4), Hue::Red), Hue::Violet.rgb());
    assert_eq!(family_color(Some(5), Hue::Red), Hue::Orange.rgb());
}

#[test]
fn families_beyond_the_palette_and_others_are_grey() {
    assert_eq!(family_color(Some(5), Hue::Violet), OTHERS_COLOR);
    assert_eq!(family_color(Some(6), Hue::Red), OTHERS_COLOR);
    assert_eq!(family_color(None, Hue::Violet), OTHERS_COLOR);
    assert_ne!(OTHERS_COLOR, FAVORITES_COLOR);
}

#[test]
fn no_family_wears_the_gold_of_the_favourites() {
    for live in Hue::ALL {
        for index in 0..8 {
            assert_ne!(family_color(Some(index), live), FAVORITES_COLOR);
        }
    }
}
