use winit::dpi::PhysicalSize;

use super::*;
use crate::canvas::Fit;
use crate::skills::stock::tests::skill;

const WINDOW: Context = Context {
    used: 147_000,
    base: 21_000,
    window: 1_000_000,
};

pub(crate) fn layout() -> Layout {
    Layout::fitted(
        PhysicalSize::new(1_440, 900),
        1.0,
        Fit {
            size: 1.0,
            ..Fit::default()
        },
    )
}

fn catalog() -> Catalog {
    Catalog::of(vec![
        skill("rust-router", 300),
        skill("simplify", 70),
        skill("m01-ownership", 200),
    ])
}

fn shown<'a>(
    catalog: &'a Catalog,
    loaded: &'a [String],
    context: Context,
    exchanges: u64,
) -> Shown<'a> {
    Shown {
        catalog: Some(catalog),
        loaded,
        favorites: &[],
        context,
        exchanges,
    }
}

fn surface(area: Area) -> f32 {
    area.width * area.height
}

#[test]
fn an_unknown_context_shows_the_system_alone_over_the_whole_map() {
    let catalog = catalog();
    let unknown = Context {
        used: 0,
        base: 0,
        window: 1_000_000,
    };

    let board = Board::of(&layout(), &shown(&catalog, &[], unknown, 0), ("", 0));

    assert_eq!(board.blocks.len(), 1);
    assert_eq!(board.blocks[0].part, Part::System);
    assert!((surface(board.blocks[0].area) - surface(board.frame.map)).abs() < 1.0);
    assert_eq!(board.shrink, None);
}

#[test]
fn the_conversation_takes_what_the_context_holds_beyond_the_system() {
    let catalog = catalog();

    let board = Board::of(&layout(), &shown(&catalog, &[], WINDOW, 3), ("", 0));

    let parts: Vec<(Part, u64)> = board
        .blocks
        .iter()
        .map(|block| (block.part, block.tokens))
        .collect();
    assert_eq!(
        parts,
        [(Part::System, 21_000), (Part::Conversation, 126_000)]
    );
    let ratio = surface(board.blocks[1].area) / surface(board.blocks[0].area);
    assert!((ratio - 6.0).abs() < 0.01);
}

#[test]
fn no_conversation_block_before_the_first_exchange() {
    let catalog = catalog();

    let board = Board::of(&layout(), &shown(&catalog, &[], WINDOW, 0), ("", 0));

    assert!(
        board
            .blocks
            .iter()
            .all(|block| block.part != Part::Conversation)
    );
}

#[test]
fn loaded_skills_share_an_enlarged_zone_in_equal_tiles() {
    let catalog = catalog();
    let loaded = ["rust-router".to_owned(), "simplify".to_owned()];

    let board = Board::of(&layout(), &shown(&catalog, &loaded, WINDOW, 3), ("", 0));

    let tiles: Vec<&Block> = board
        .blocks
        .iter()
        .filter(|block| matches!(block.part, Part::Skill(_)))
        .collect();
    assert_eq!(
        tiles.iter().map(|tile| tile.part).collect::<Vec<_>>(),
        [Part::Skill(0), Part::Skill(1)]
    );
    assert_eq!(
        tiles.iter().map(|tile| tile.tokens).collect::<Vec<_>>(),
        [300, 70]
    );
    assert!((surface(tiles[0].area) - surface(tiles[1].area)).abs() < 1.0);
    let zone: f32 = tiles.iter().map(|tile| surface(tile.area)).sum();
    let share = f64::from(zone / surface(board.frame.map));
    assert!((share - SKILL_TILE_SHARE * 2.0_f64.sqrt()).abs() < 0.001);
}

#[test]
fn the_skills_zone_never_takes_more_than_half() {
    assert!((zone_share(0)).abs() < f64::EPSILON);
    assert!((zone_share(1) - SKILL_TILE_SHARE).abs() < f64::EPSILON);
    assert!((zone_share(100) - SKILL_ZONE_MAX_SHARE).abs() < f64::EPSILON);
}

#[test]
fn a_skill_unknown_to_the_catalog_costs_nothing() {
    let catalog = catalog();
    let loaded = ["gone".to_owned()];

    let board = Board::of(&layout(), &shown(&catalog, &loaded, WINDOW, 3), ("", 0));

    let tile = board
        .blocks
        .iter()
        .find(|block| block.part == Part::Skill(0))
        .unwrap();
    assert_eq!(tile.tokens, 0);
}

#[test]
fn squares_shrink_only_when_the_map_would_make_them_too_large() {
    let catalog = catalog();
    let small = Context {
        used: 2_000,
        base: 1_000,
        window: 1_000_000,
    };

    let large = Board::of(&layout(), &shown(&catalog, &[], small, 1), ("", 0));
    let usual = Board::of(&layout(), &shown(&catalog, &[], WINDOW, 1), ("", 0));

    let factor = large.shrink.unwrap();
    assert!(factor > 1.0);
    let largest = side_of(300, &large.column);
    assert!((largest - SQUARE_MAX).abs() < 0.01);
    assert_eq!(usual.shrink, None);
}

#[test]
fn finds_the_block_and_the_row_under_a_point() {
    let catalog = catalog();
    let board = Board::of(&layout(), &shown(&catalog, &[], WINDOW, 3), ("", 0));

    let system = board.blocks[0].area;
    assert_eq!(
        board
            .block_at([system.left + 1.0, system.top + 1.0])
            .map(|block| block.part),
        Some(Part::System)
    );
    assert!(board.block_at([board.frame.list[0], system.top]).is_none());
    let row = board.rows[1];
    let x = board.frame.list[0] + 10.0;
    assert_eq!(
        board.row_at([x, row.top + 1.0]).map(|found| found.item),
        Some(1)
    );
    assert_eq!(
        board.row_at([board.frame.list[0] - ROW_REACH - 1.0, row.top + 1.0]),
        None
    );
    assert_eq!(
        board.row_at([board.frame.list[1] + 1.0, row.top + 1.0]),
        None
    );
    assert!(board.holds_in_map([system.left, system.top]));
    assert!(!board.holds_in_map([board.frame.list[0], system.top]));
}

#[test]
fn a_share_of_nothing_is_nothing_and_never_beyond_the_whole() {
    assert!(whole_share(10, 0).abs() < f32::EPSILON);
    assert!((whole_share(250, 1_000) - 0.25).abs() < f32::EPSILON);
    assert!((whole_share(2_000, 1_000) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn squares_shrink_by_how_much_larger_the_map_would_draw_them() {
    let catalog = catalog();
    let small = Context {
        used: 2_000,
        base: 1_000,
        window: 1_000_000,
    };
    let loaded = ["simplify".to_owned()];

    let board = Board::of(&layout(), &shown(&catalog, &loaded, small, 1), ("", 0));

    let map = f64::from(board.frame.map.width) * f64::from(board.frame.map.height);
    let share = zone_share(1);
    assert!(share > 0.0);
    let map_scale = map * (1.0 - share) / counted(2_000);
    let biggest = f64::from(SQUARE_MAX).powi(2) / counted(300);
    let factor = board.shrink.unwrap();
    assert!(
        (factor - map_scale / biggest).abs() < 1e-6 * factor,
        "{factor}"
    );
}

#[test]
fn a_row_reaches_half_a_gap_around_it_and_from_left_of_the_list_to_its_right_edge() {
    let catalog = catalog();
    let board = Board::of(&layout(), &shown(&catalog, &[], WINDOW, 3), ("", 0));
    let [left, right] = board.frame.list;
    let first = board.rows[0];
    let last = *board.rows.last().unwrap();
    let reach = ROW_GAP / 2.0;
    let item_at = |at: [f32; 2]| board.row_at(at).map(|row| row.item);

    assert_eq!(
        item_at([left - ROW_REACH, first.top + 1.0]),
        Some(first.item)
    );
    assert_eq!(item_at([right, first.top + 1.0]), Some(first.item));
    assert_eq!(item_at([left, first.top - reach + 0.5]), Some(first.item));
    assert_eq!(item_at([left, first.top - reach - 0.5]), None);
    assert_eq!(
        item_at([left, last.top + last.height + reach - 0.5]),
        Some(last.item)
    );
    assert_eq!(item_at([left, last.top + last.height + reach + 0.5]), None);
}
