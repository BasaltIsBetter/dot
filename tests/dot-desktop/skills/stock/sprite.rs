use super::*;

fn drawn(sprite: Sprite) -> Vec<String> {
    (0..SPRITE_SIDE)
        .map(|row| {
            (0..SPRITE_SIDE)
                .map(|column| {
                    if sprite.is_filled(column, row) {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect()
        })
        .collect()
}

#[test]
fn draws_what_the_prototype_draws_for_the_same_names() {
    let sprites = sprites_of(["m06-error-handling", "rust-router", "simplify"].into_iter());

    assert_eq!(
        drawn(sprites[0]),
        [
            "#......#", "#..##..#", ".######.", "########", ".#....#.", "#.####.#", ".######.",
            "...##..."
        ]
    );
    assert_eq!(
        drawn(sprites[1]),
        [
            "#......#", "........", "##.##.##", "#..##..#", ".######.", ".#.##.#.", "#.#..#.#",
            "..####.."
        ]
    );
    assert_eq!(
        drawn(sprites[2]),
        [
            "########", "#.####.#", "..#..#..", ".##..##.", "##....##", ".######.", "........",
            "..#..#.."
        ]
    );
}

#[test]
fn every_sprite_is_mirrored_balanced_and_its_own() {
    let names: Vec<String> = (0..300).map(|index| format!("skill-{index}")).collect();
    let sprites = sprites_of(names.iter().map(String::as_str));

    let mut seen = std::collections::BTreeSet::new();
    for sprite in &sprites {
        for row in 0..SPRITE_SIDE {
            for column in 0..SPRITE_SIDE {
                assert_eq!(
                    sprite.is_filled(column, row),
                    sprite.is_filled(SPRITE_SIDE - 1 - column, row)
                );
            }
        }
        let filled = (0..SPRITE_SIDE)
            .flat_map(|row| (0..HALF).map(move |column| (column, row)))
            .filter(|&(column, row)| sprite.is_filled(column, row))
            .count();
        assert!((12..=22).contains(&filled));
        let empty = (0..SPRITE_SIDE)
            .filter(|&row| (0..SPRITE_SIDE).all(|column| !sprite.is_filled(column, row)))
            .count();
        assert!(empty <= 1);
        assert!((0..SPRITE_SIDE).any(|row| sprite.is_filled(INNERMOST, row)));
        assert!(seen.insert(*sprite));
    }
}

#[test]
fn a_name_always_draws_the_same_sprite() {
    let first = sprites_of(["rust-router"].into_iter());
    let again = sprites_of(["rust-router"].into_iter());

    assert_eq!(first, again);
}

#[test]
fn an_unbalanced_draw_is_drawn_again() {
    let empty = Sprite::default();
    let full = Sprite {
        rows: [u8::MAX; SPRITE_SIDE],
    };

    assert!(!empty.is_balanced());
    assert!(!full.is_balanced());
}

#[test]
fn runs_cover_each_filled_cell_once_from_the_left() {
    let sprite = sprites_of(["simplify"].into_iter())[0];

    let mut covered = std::collections::BTreeSet::new();
    let mut previous = None;
    for run in sprite.runs() {
        assert!(previous <= Some((run.row, run.start)));
        previous = Some((run.row, run.start));
        assert!(run.length > 0);
        assert!(run.start == 0 || !sprite.is_filled(run.start - 1, run.row));
        assert!(!sprite.is_filled(run.start + run.length, run.row));
        for column in run.start..run.start + run.length {
            assert!(covered.insert((column, run.row)));
        }
    }
    let filled: std::collections::BTreeSet<(usize, usize)> = (0..SPRITE_SIDE)
        .flat_map(|row| (0..SPRITE_SIDE).map(move |column| (column, row)))
        .filter(|&(column, row)| sprite.is_filled(column, row))
        .collect();
    assert_eq!(covered, filled);
}

#[test]
fn nothing_is_filled_outside_the_grid() {
    let sprite = Sprite {
        rows: [u8::MAX; SPRITE_SIDE],
    };

    assert!(sprite.is_filled(SPRITE_SIDE - 1, SPRITE_SIDE - 1));
    assert!(!sprite.is_filled(SPRITE_SIDE, 0));
    assert!(!sprite.is_filled(0, SPRITE_SIDE));
}
