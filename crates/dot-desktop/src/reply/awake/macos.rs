use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};

use crate::reply::awake::Wakefulness;

const CLAUDE_IS_WORKING: &str = "Claude is working in Dot";

pub(crate) struct SystemWakefulness;

impl Wakefulness for SystemWakefulness {
    type Hold = Retained<ProtocolObject<dyn NSObjectProtocol>>;

    fn hold(&self) -> Self::Hold {
        autoreleasepool(|_| {
            NSProcessInfo::processInfo().beginActivityWithOptions_reason(
                NSActivityOptions::UserInitiated,
                &NSString::from_str(CLAUDE_IS_WORKING),
            )
        })
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/reply/awake/macos.rs"]
mod tests;
