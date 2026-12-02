use dot_api::Hue;

use super::tile::TILE_FILL;
use super::*;
use crate::skills::Drag;
use crate::skills::stock::tests::read;
use crate::skills::stock::{FAVORITES_COLOR, OTHERS_COLOR};
use crate::skills::view::pen::tinted;
use crate::skills::view::tests::{drawn, facts, open, texts};

fn rgb_of(paint: Paint) -> [u8; 3] {
    paint.rgb()
}

#[test]
fn a_loaded_skill_fills_its_tile_with_its_family_s_colour() {
    let mut skills = read(&[("rust-router", 300), ("rust-learner", 100)]);
    skills.load("rust-router");

    let scene = drawn(&open(), &facts(&skills), None);

    let blue = Hue::Blue.rgb();
    let fill = tinted(blue, TILE_FILL).rgb();
    assert!(
        scene
            .grounds
            .iter()
            .any(|ground| rgb_of(ground.color) == fill)
    );
    assert!(scene.marks.iter().any(|mark| rgb_of(mark.color) == blue));
    assert!(
        texts(&scene)
            .iter()
            .any(|text| text.contains("router") && text.contains("300"))
    );
}

#[test]
fn a_favourite_is_gold_and_a_skill_without_a_family_grey() {
    let mut skills = read(&[("simplify", 70), ("dataviz", 50)]);
    skills.load("simplify");
    skills.load("dataviz");
    let favorites = ["simplify".to_owned()];
    let mut facts = facts(&skills);
    facts.favorites = &favorites;

    let scene = drawn(&open(), &facts, None);

    let grounds: Vec<[u8; 3]> = scene
        .grounds
        .iter()
        .map(|ground| rgb_of(ground.color))
        .collect();
    assert!(grounds.contains(&tinted(FAVORITES_COLOR, TILE_FILL).rgb()));
    assert!(grounds.contains(&tinted(OTHERS_COLOR, TILE_FILL).rgb()));
}

#[test]
fn the_pixel_art_shows_only_when_the_setting_says_so() {
    let mut skills = read(&[("simplify", 70)]);
    skills.load("simplify");
    let mut without = facts(&skills);
    without.sprites = false;

    let with_art = drawn(&open(), &facts(&skills), None).marks.len();
    let plain = drawn(&open(), &without, None).marks.len();

    assert!(with_art > plain);
}

#[test]
fn the_pointer_outlines_the_block_it_is_on_and_explains_it() {
    let mut skills = read(&[("simplify", 70)]);
    skills.load("simplify");
    let page = open();
    let facts = facts(&skills);
    let board = page.board(&crate::skills::board::tests::layout(), &facts);
    let system = board
        .blocks
        .iter()
        .find(|block| block.part == Part::System)
        .unwrap()
        .area;

    let scene = drawn(&page, &facts, Some([system.left + 4.0, system.top + 4.0]));

    assert!(
        texts(&scene)
            .iter()
            .any(|text| text.contains("skills-always-there"))
    );
    let white = scene
        .marks
        .iter()
        .filter(|mark| rgb_of(mark.color) == [0xff, 0xff, 0xff])
        .count();
    assert!(white >= 4);
}

#[test]
fn a_skill_just_loaded_glows_in_the_live_colour() {
    let mut skills = read(&[("simplify", 70)]);
    skills.load("simplify");
    let mut page = open();
    page.flash("simplify", std::time::Instant::now());

    let scene = drawn(&page, &facts(&skills), None);

    let live = Hue::Violet.rgb();
    assert!(
        scene.marks.iter().any(|mark| mark.color.heat > 0
            && mark.color.rgb_in(dot_transcript::Palette { live }) == live)
    );
}

#[test]
fn the_conversation_tells_its_exchanges_and_the_start_of_its_last_prompt() {
    let skills = read(&[]);

    let scene = drawn(&open(), &facts(&skills), None);

    let texts = texts(&scene);
    assert!(texts.contains(&"skills-conversation · 3 skills-exchanges".to_owned()));
    assert!(texts.contains(&"skills-last-prompt(pourquoi la barre d'état sa…)".to_owned()));
    assert!(texts.contains(&"126k".to_owned()));
}

#[test]
fn the_legend_names_the_favourites_and_each_coloured_family() {
    let skills = read(&[
        ("rust-router", 1),
        ("rust-learner", 1),
        ("m01-a", 1),
        ("m02-b", 1),
        ("simplify", 1),
    ]);

    let texts = texts(&drawn(&open(), &facts(&skills), None));

    assert!(texts.iter().any(|text| text.ends_with("skills-favorites")));
    assert!(texts.contains(&"rust".to_owned()));
    assert!(texts.contains(&"m".to_owned()));
}

#[test]
fn a_dragged_skill_wears_a_tag_by_the_pointer_and_fades_in_its_tile() {
    let mut skills = read(&[("simplify", 70)]);
    skills.load("simplify");
    let mut page = open();
    page.drag = Some(Drag {
        held: crate::skills::Held::Loaded("simplify".to_owned()),
        from: [0.0, 0.0],
        moved: true,
    });

    let scene = drawn(&page, &facts(&skills), Some([1_100.0, 500.0]));

    assert!(texts(&scene).iter().any(|text| text == "simplify"));
    assert!(
        scene
            .marks
            .iter()
            .any(|mark| mark.color.ink == dot_transcript::Ink::Live)
    );
    let dim = tinted(OTHERS_COLOR, TILE_FILL)
        .dimmed(opacity(DRAGGED))
        .rgb();
    assert!(
        scene
            .grounds
            .iter()
            .any(|ground| rgb_of(ground.color) == dim)
    );
}

#[test]
fn an_unknown_context_shows_dashes_for_the_system() {
    let skills = read(&[]);
    let mut unknown = facts(&skills);
    unknown.context.used = 0;
    unknown.exchanges = 0;

    let texts = texts(&drawn(&open(), &unknown, None));

    assert!(texts.contains(&"–––".to_owned()));
}

#[test]
fn the_gauge_fills_as_much_as_the_context_is_used() {
    let skills = read(&[]);
    let page = open();
    let facts = facts(&skills);
    let gauge = page
        .board(&crate::skills::board::tests::layout(), &facts)
        .frame
        .gauge;

    let scene = drawn(&page, &facts, None);

    let filled = scene
        .marks
        .iter()
        .find(|mark| {
            (mark.left - gauge.left.round()).abs() < 1.0 && mark.color == Paint::ink(Ink::Receding)
        })
        .unwrap();
    assert!((filled.height - (gauge.height * 0.147).round()).abs() <= 1.0);
}
