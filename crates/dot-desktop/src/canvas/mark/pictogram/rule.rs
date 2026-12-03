use crate::canvas::layout::Layout;
use crate::canvas::mark::shape::{Paint, Rectangle};
use dot_transcript::{OPAQUE, index, opacity};

const WEIGHT: f32 = 1.0;
const OVERLAP: f32 = 1.0;
const HALF: f32 = 0.5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the four directions a box-drawing character reaches, and whether it turns round"
)]
pub(super) struct Arms {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    round: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cell {
    pub(super) left: f32,
    pub(super) right: f32,
    pub(super) top: f32,
    pub(super) bottom: f32,
}

impl Arms {
    pub(super) const fn of(character: char) -> Option<Self> {
        let [up, down, left, right, round] = match character {
            '─' => [false, false, true, true, false],
            '│' => [true, true, false, false, false],
            '┌' => [false, true, false, true, false],
            '┐' => [false, true, true, false, false],
            '└' => [true, false, false, true, false],
            '┘' => [true, false, true, false, false],
            '├' => [true, true, false, true, false],
            '┤' => [true, true, true, false, false],
            '┬' => [false, true, true, true, false],
            '┴' => [true, false, true, true, false],
            '┼' => [true, true, true, true, false],
            '╭' => [false, true, false, true, true],
            '╮' => [false, true, true, false, true],
            '╰' => [true, false, false, true, true],
            '╯' => [true, false, true, false, true],
            _ => return None,
        };
        Some(Self {
            up,
            down,
            left,
            right,
            round,
        })
    }

    pub(super) fn drawn(self, cell: Cell, layout: &Layout, color: Paint) -> Vec<Rectangle> {
        let weight = layout.scaled(WEIGHT).max(Layout::HAIRLINE);
        let x = ((cell.left + cell.right - weight) * HALF).round();
        let y = ((cell.top + cell.bottom - weight) * HALF).round();
        let centre = [x + weight * HALF, y + weight * HALF];
        let mut drawn = Vec::new();
        let ends = if self.round {
            let radius = ((cell.right - cell.left) * HALF).round();
            let towards = [
                if self.right { 1.0 } else { -1.0 },
                if self.down { 1.0 } else { -1.0 },
            ];
            drawn.extend(arc(centre, towards, radius, weight, color));
            Ends {
                up: (centre[1] - radius).round(),
                down: (centre[1] + radius).round(),
                left: (centre[0] - radius).round(),
                right: (centre[0] + radius).round(),
            }
        } else {
            Ends {
                up: y + weight,
                down: y,
                left: x + weight,
                right: x,
            }
        };
        let rectangle = |left: f32, top: f32, width: f32, height: f32| Rectangle {
            left,
            top,
            width,
            height,
            color,
        };
        if self.up {
            drawn.push(rectangle(x, cell.top, weight, ends.up - cell.top));
        }
        if self.down {
            let height = cell.bottom + OVERLAP - ends.down;
            drawn.push(rectangle(x, ends.down, weight, height));
        }
        if self.left {
            drawn.push(rectangle(cell.left, y, ends.left - cell.left, weight));
        }
        if self.right {
            drawn.push(rectangle(ends.right, y, cell.right - ends.right, weight));
        }
        drawn.retain(|rectangle| rectangle.width > 0.0 && rectangle.height > 0.0);
        drawn
    }
}

struct Ends {
    up: f32,
    down: f32,
    left: f32,
    right: f32,
}

fn arc(
    centre: [f32; 2],
    [towards_x, towards_y]: [f32; 2],
    radius: f32,
    weight: f32,
    color: Paint,
) -> Vec<Rectangle> {
    let middle = [
        centre[0] + towards_x * radius,
        centre[1] + towards_y * radius,
    ];
    let reach = radius + weight;
    let mut drawn = Vec::new();
    for top in pixels(middle[1] - towards_y * reach, middle[1]) {
        for left in pixels(middle[0] - towards_x * reach, middle[0]) {
            let distance = (left + HALF - middle[0]).hypot(top + HALF - middle[1]);
            let coverage = weight * HALF + HALF - (distance - radius).abs();
            if coverage <= 0.0 {
                continue;
            }
            let shade = opacity(f64::from(coverage.min(1.0)));
            drawn.push(Rectangle {
                left,
                top,
                width: 1.0,
                height: 1.0,
                color: if shade == OPAQUE {
                    color
                } else {
                    color.dimmed(shade)
                },
            });
        }
    }
    drawn
}

fn pixels(from: f32, to: f32) -> impl Iterator<Item = f32> {
    let low = from.min(to).floor();
    let count = index(f64::from((from.max(to) - low).ceil()));
    let count = u16::try_from(count).unwrap_or(0);
    (0..count).map(move |step| low + f32::from(step))
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/canvas/mark/pictogram/rule.rs"]
mod tests;
