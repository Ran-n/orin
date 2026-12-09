// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:53:03.063156
//+ Revised: 	2026/11/29 03:04:32.344788
// -----------------------------------------------------------------------------

//! The statuses a tool call goes through, as ACP names them, and the one Orin adds for a call its
//! turn left unfinished. Every place that asks whether a call is over asks here.

/// The call was announced and hasn't started.
pub(crate) const PENDING: &str = "pending";
pub(crate) const IN_PROGRESS: &str = "in_progress";
pub(crate) const COMPLETED: &str = "completed";
/// Orin's own: the turn ended (stopped, failed or finished) with no result for the call.
pub const STOPPED: &str = "cancelled";

/// The call still has work to do. A status Orin doesn't know counts as over, so an agent that
/// invents one doesn't leave the call running forever.
pub(crate) fn is_running(status: &str) -> bool {
    matches!(status, PENDING | IN_PROGRESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The call ended with an error; nothing outside these tests asks for it by name.
    const FAILED: &str = "failed";

    #[test]
    fn unit_only_announced_and_started_calls_are_running() {
        assert!(is_running(PENDING) && is_running(IN_PROGRESS));
        for over in [COMPLETED, FAILED, STOPPED, "teleported", ""] {
            assert!(!is_running(over), "{over}");
        }
    }
}
