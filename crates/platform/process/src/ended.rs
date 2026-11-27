// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:45.691515
//+ Revised: 	2026/11/25 19:51:00.931265
// -----------------------------------------------------------------------------

//! Waiting, within a limit, for a process that is not ours to end, as a restarted Orin does for the
//! one it replaces.
//!
//! Doesn't own: stopping processes (`ProcessTree`), or waiting for children Orin started.

#[cfg(unix)]
use crate::unix as system;
#[cfg(windows)]
use crate::windows as system;
use std::{io, time::Duration};

/// How a wait for another process ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waited {
    /// It is not running: it ended in time, or before the wait began.
    Ended,
    /// It still ran when the limit passed.
    StillRunning,
}

/// Wait until process `id` is no longer running, for at most `limit`. An id nothing runs under
/// counts as ended. An error means the process could not be watched, such as another user's on
/// Windows.
pub fn wait_for_end(id: u32, limit: Duration) -> io::Result<Waited> {
    system::wait_for_end(id, limit)
}
