use std::cmp::Ordering;

const NAME_BREAKS: [char; 2] = ['-', ':'];
const PREFIX: u8 = 40;
const SEGMENT: u8 = 30;
const INITIALS: u8 = 25;
const SUBSTRING: u8 = 20;
const SCATTERED: u8 = 10;
const SHORTEST_SCATTERED: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Match {
    pub(crate) score: u8,
    pub(crate) hits: Vec<usize>,
}

pub(crate) fn matched(name: &str, query: &str) -> Option<Match> {
    let wanted: Vec<char> = query.chars().map(lower).collect();
    if wanted.is_empty() {
        return Some(Match {
            score: 0,
            hits: Vec::new(),
        });
    }
    let letters: Vec<char> = name.chars().map(lower).collect();
    if let Some(at) = letters
        .windows(wanted.len())
        .position(|window| window == wanted)
    {
        let score = if at == 0 {
            PREFIX
        } else if starts_a_segment(&letters, at) {
            SEGMENT
        } else {
            SUBSTRING
        };
        return Some(Match {
            score,
            hits: (at..at + wanted.len()).collect(),
        });
    }
    if let Some(hits) = initials(&letters, &wanted) {
        return Some(Match {
            score: INITIALS,
            hits,
        });
    }
    if wanted.len() < SHORTEST_SCATTERED {
        return None;
    }
    scattered(&letters, &wanted).map(|hits| Match {
        score: SCATTERED,
        hits,
    })
}

pub(crate) fn search_order(
    (first, first_name, first_favorite): (&Match, &str, bool),
    (second, second_name, second_favorite): (&Match, &str, bool),
) -> Ordering {
    let start = |found: &Match| found.hits.first().copied().unwrap_or_default();
    let end = |found: &Match| found.hits.last().copied().unwrap_or_default();
    second
        .score
        .cmp(&first.score)
        .then(start(first).cmp(&start(second)))
        .then(end(first).cmp(&end(second)))
        .then(first_name.chars().count().cmp(&second_name.chars().count()))
        .then(second_favorite.cmp(&first_favorite))
        .then(first_name.cmp(second_name))
}

fn initials(letters: &[char], wanted: &[char]) -> Option<Vec<usize>> {
    let mut hits = Vec::with_capacity(wanted.len());
    let mut from = 0;
    for &letter in wanted {
        let found = (from..letters.len())
            .find(|&index| letters[index] == letter && starts_a_segment(letters, index))?;
        hits.push(found);
        from = found + 1;
    }
    Some(hits)
}

fn scattered(letters: &[char], wanted: &[char]) -> Option<Vec<usize>> {
    let mut hits = Vec::with_capacity(wanted.len());
    let mut from = 0;
    for &letter in wanted {
        let found = (from..letters.len()).find(|&index| letters[index] == letter)?;
        hits.push(found);
        from = found + 1;
    }
    Some(hits)
}

fn starts_a_segment(letters: &[char], index: usize) -> bool {
    index == 0 || NAME_BREAKS.contains(&letters[index - 1])
}

fn lower(letter: char) -> char {
    letter.to_lowercase().next().unwrap_or(letter)
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/skills/stock/search.rs"]
mod tests;
