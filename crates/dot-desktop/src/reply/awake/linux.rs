use crate::reply::awake::Wakefulness;

pub(crate) struct SystemWakefulness;

impl Wakefulness for SystemWakefulness {
    type Hold = ();

    fn hold(&self) -> Self::Hold {}
}
