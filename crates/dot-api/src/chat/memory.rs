/// What a [`Chat`](crate::Chat) keeps of its conversation for the next launch.
///
/// The history may run to tens of mebibytes and only grows while the round stays the same: a
/// [`Journal`](crate::Journal) then writes only what it gained since the memory before, and
/// writes it whole again when the round changes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Memory<'a> {
    /// What the conversation needs besides its history: small, written whole each time.
    pub state: Vec<u8>,
    /// What Claude was told and answered so far.
    pub history: &'a [u8],
    /// Number of the conversation the history belongs to. While it stays the same, each history
    /// begins with the one remembered before it; it changes whenever the history starts again.
    pub round: u64,
}

/// What a [`Journal`](crate::Journal) gives back of the last [`Memory`] it kept, for
/// [`Chat::recall`](crate::Chat::recall).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recalled {
    /// The [`Memory::state`] kept.
    pub state: Vec<u8>,
    /// The [`Memory::history`] kept.
    pub history: Vec<u8>,
}
