// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:49:41.847669
//+ Revised: 	2026/11/24 07:48:14.857830
// -----------------------------------------------------------------------------

//! Who wins when a download is cancelled just as it is being installed: whichever came first.
//!
//! Says only whether a download may go on; stopping it and deleting its file is the download's
//! own work, and what the window shows is the interface's.

use std::sync::atomic::{AtomicU8, Ordering};

/// The download runs and may still be cancelled.
const RUNNING: u8 = 0;
/// Cancel or quit came first: nothing may be installed.
const REQUESTED: u8 = 1;
/// The install came first: the program is being replaced, so a cancel no longer counts.
const INSTALLING: u8 = 2;

/// One download's way to be stopped. A single value holds both the cancel and the install, so a
/// cancel either stops the install or is refused; it is never accepted and then ignored.
#[derive(Debug, Default)]
pub struct Cancel(AtomicU8);

impl Cancel {
    /// Ask the download to stop. `false` when it is already being installed.
    pub fn request(&self) -> bool {
        self.advance(REQUESTED)
    }

    /// Whether the download was asked to stop.
    pub fn requested(&self) -> bool {
        self.0.load(Ordering::Acquire) == REQUESTED
    }

    /// Claim the download for installing. `false` when it was cancelled first.
    pub fn begin_install(&self) -> bool {
        self.advance(INSTALLING)
    }

    /// Whether a cancel would still count.
    pub fn possible(&self) -> bool {
        self.0.load(Ordering::Acquire) == RUNNING
    }

    /// Move from running to `state`; `true` when it is there now, whoever moved it.
    fn advance(&self, state: u8) -> bool {
        match self
            .0
            .compare_exchange(RUNNING, state, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => true,
            Err(current) => current == state,
        }
    }
}

#[cfg(test)]
mod tests;
