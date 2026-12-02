use crate::canvas::mark::icon::Dots;

pub(super) const FILLED: Dots = [
    "....#....",
    "...###...",
    "#########",
    ".#######.",
    "..#####..",
    ".###.###.",
    "##.....##",
];

pub(super) const HOLLOW: Dots = [
    "....#....",
    "...#.#...",
    "####.####",
    ".#.....#.",
    "..#...#..",
    ".#..#..#.",
    "##.....##",
];

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/canvas/mark/star.rs"]
mod tests;
