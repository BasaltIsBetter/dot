use dot_transcript::to_f32;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Area {
    pub(crate) left: f32,
    pub(crate) top: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
}

impl Area {
    pub(crate) fn holds(self, [x, y]: [f32; 2]) -> bool {
        (self.left..=self.right()).contains(&x) && (self.top..=self.bottom()).contains(&y)
    }

    pub(crate) fn right(self) -> f32 {
        self.left + self.width
    }

    pub(crate) fn bottom(self) -> f32 {
        self.top + self.height
    }
}

pub(crate) fn squarify(values: &[f64], area: Area) -> Vec<(usize, Area)> {
    let mut remaining: Vec<(usize, f64)> = values
        .iter()
        .copied()
        .enumerate()
        .filter(|&(_, value)| value > 0.0 && value.is_finite())
        .collect();
    let total: f64 = remaining.iter().map(|&(_, value)| value).sum();
    let mut placed = Vec::with_capacity(remaining.len());
    if total <= 0.0 || area.width <= 0.0 || area.height <= 0.0 {
        return placed;
    }
    let [mut left, mut top] = [f64::from(area.left), f64::from(area.top)];
    let [mut width, mut height] = [f64::from(area.width), f64::from(area.height)];
    let scale = width * height / total;
    while !remaining.is_empty() {
        let side = width.min(height);
        let mut count = 1;
        while count < remaining.len()
            && worst(&remaining[..=count], side, scale) <= worst(&remaining[..count], side, scale)
        {
            count += 1;
        }
        let row: Vec<(usize, f64)> = remaining.drain(..count).collect();
        let thickness = row.iter().map(|&(_, value)| value).sum::<f64>() * scale / side;
        let across = width >= height;
        let mut along = if across { top } else { left };
        for (index, value) in row {
            let length = value * scale / thickness;
            let [x, y, w, h] = if across {
                [left, along, thickness, length]
            } else {
                [along, top, length, thickness]
            };
            placed.push((index, area_of(x, y, w, h)));
            along += length;
        }
        if across {
            left += thickness;
            width -= thickness;
        } else {
            top += thickness;
            height -= thickness;
        }
    }
    placed
}

fn worst(row: &[(usize, f64)], side: f64, scale: f64) -> f64 {
    let areas = row.iter().map(|&(_, value)| value * scale);
    let total: f64 = areas.clone().sum();
    let largest = areas.clone().fold(f64::MIN, f64::max);
    let smallest = areas.fold(f64::MAX, f64::min);
    let squared = side * side;
    (squared * largest / (total * total)).max(total * total / (squared * smallest))
}

fn area_of(left: f64, top: f64, width: f64, height: f64) -> Area {
    Area {
        left: to_f32(left),
        top: to_f32(top),
        width: to_f32(width),
        height: to_f32(height),
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/board/squarify.rs"]
mod tests;
