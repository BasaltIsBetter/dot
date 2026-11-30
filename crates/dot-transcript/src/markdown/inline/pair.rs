use crate::markdown::inline::run::{
    RULE_OF_THREE, Run, STRIKE_LENGTH, STRONG_LENGTH, Stress, TILDE, slot_of,
};

const SLOTS: usize = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Paired {
    pub(super) optimistic: bool,
    pub(super) withheld: bool,
}

#[derive(Debug, Default)]
struct Openers {
    stacks: [Vec<usize>; SLOTS],
    bottoms: [[[usize; RULE_OF_THREE]; 2]; SLOTS],
}

pub(super) fn pair(runs: &mut [Run], open: bool) -> Paired {
    let mut openers = Openers::default();
    for closer in 0..runs.len() {
        if runs[closer].can_close {
            openers.close(runs, closer);
        }
        if runs[closer].can_open && runs[closer].remaining() > 0 {
            openers.stacks[slot_of(runs[closer].character)].push(closer);
        }
    }

    let mut paired = Paired::default();
    if !open {
        return paired;
    }
    for &opener in openers.stacks.iter().flatten() {
        paired.optimistic = true;
        runs[opener].open_till_the_end();
    }
    for run in runs.iter_mut().filter(|run| run.at_end) {
        paired.withheld |= run.withhold_the_rest();
    }
    paired
}

impl Openers {
    fn close(&mut self, runs: &mut [Run], closer: usize) {
        let slot = slot_of(runs[closer].character);
        let kind = [
            usize::from(runs[closer].can_open),
            runs[closer].length % RULE_OF_THREE,
        ];
        while runs[closer].remaining() > 0 {
            let stack = &self.stacks[slot];
            let bottom = &mut self.bottoms[slot][kind[0]][kind[1]];
            let lowest = *bottom;
            let Some(found) = stack[lowest..]
                .iter()
                .rposition(|&opener| runs[opener].fits(&runs[closer]))
                .map(|found| lowest + found)
            else {
                *bottom = stack.len();
                return;
            };
            let opener = stack[found];
            let used = used_between(&runs[opener], &runs[closer]);
            let stress = stress_of(runs[closer].character, used);
            runs[opener].open(used, stress);
            runs[closer].close(used, stress);
            for stack in &mut self.stacks {
                let kept = stack.partition_point(|&other| other <= opener);
                stack.truncate(kept);
            }
            if runs[opener].remaining() == 0 {
                self.stacks[slot].pop();
            }
            self.lower_the_bottoms();
        }
    }

    fn lower_the_bottoms(&mut self) {
        for (stack, bottoms) in self.stacks.iter().zip(&mut self.bottoms) {
            for bottom in bottoms.iter_mut().flatten() {
                *bottom = (*bottom).min(stack.len());
            }
        }
    }
}

fn used_between(opener: &Run, closer: &Run) -> usize {
    if opener.character == TILDE {
        return STRIKE_LENGTH;
    }
    if opener.remaining() >= STRONG_LENGTH && closer.remaining() >= STRONG_LENGTH {
        STRONG_LENGTH
    } else {
        1
    }
}

const fn stress_of(character: char, used: usize) -> Stress {
    match (character, used) {
        (TILDE, _) => Stress::Strike,
        (_, STRONG_LENGTH) => Stress::Strong,
        _ => Stress::Emphasis,
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-transcript/markdown/inline/pair.rs"]
mod tests;
