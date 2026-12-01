use std::hash::{BuildHasher, RandomState};

use serde::Serialize;

const HIGH_HALF: u8 = 0;
const LOW_HALF: u8 = 1;
const HALF_BITS: u32 = 64;
const VERSION_AND_VARIANT_BITS: u128 = 0x0000_0000_0000_f000_c000_0000_0000_0000;
const VERSION_4_RFC_4122: u128 = 0x0000_0000_0000_4000_8000_0000_0000_0000;
const DASHES_FROM_THE_END: [usize; 4] = [20, 16, 12, 8];
const DASH: char = '-';

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub(crate) struct PromptId(String);

impl PromptId {
    pub(crate) fn fresh() -> Self {
        let random = RandomState::new();
        let high = u128::from(random.hash_one(HIGH_HALF));
        let low = u128::from(random.hash_one(LOW_HALF));
        Self::from_bits(high << HALF_BITS | low)
    }

    pub(crate) fn from_bits(bits: u128) -> Self {
        let bits = bits & !VERSION_AND_VARIANT_BITS | VERSION_4_RFC_4122;
        let mut text = format!("{bits:032x}");
        for at in DASHES_FROM_THE_END {
            text.insert(at, DASH);
        }
        Self(text)
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "../../../../tests/dot-model/claude_code/prompt_id.rs"]
mod tests;
