// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:45.477354
//+ Revised: 	2026/11/25 19:51:02.028060
// -----------------------------------------------------------------------------

//! Waiting for a process on Linux and macOS, which only tell a parent when one ends: it is looked
//! up until it is gone.
//!
//! Doesn't own: the contract (`ended.rs`), or looking a process up (`members.rs`).

use super::members::is_live;
use crate::ended::Waited;
use std::{
    io, thread,
    time::{Duration, Instant},
};

/// How often the process is looked up, for the short time a wait lasts.
const LOOK: Duration = Duration::from_millis(20);

/// One that has exited but was not reaped counts as ended: whoever started it may never ask.
pub(crate) fn wait_for_end(id: u32, limit: Duration) -> io::Result<Waited> {
    // No process has an id that the system's own type can't hold.
    let Ok(process) = libc::pid_t::try_from(id) else {
        return Ok(Waited::Ended);
    };
    let deadline = Instant::now() + limit;
    while is_live(process) {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(Waited::StillRunning);
        }
        thread::sleep(left.min(LOOK));
    }
    Ok(Waited::Ended)
}
