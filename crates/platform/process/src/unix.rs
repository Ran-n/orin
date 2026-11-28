// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:35:20.764819
//+ Revised: 	2026/11/28 18:11:08.080116
// -----------------------------------------------------------------------------

//! Owning a process tree on Linux and macOS: each starts a session of its own, and stopping it
//! stops every process still in that session.
//!
//! Doesn't own: listing a session's processes (`members`), or starting and waiting for them.

use std::{
    io,
    os::unix::process::CommandExt,
    process::{Child, Command},
    sync::atomic::{AtomicBool, Ordering},
};

use crate::stop_each::stop_each;
use anyhow::{Context, Result};

mod ended;
mod members;

pub(crate) use ended::wait_for_end;

pub struct ProcessTree {
    session: libc::pid_t,
    /// Set once the owner has reaped the session leader. Until then the leader's id is held
    /// (by the leader, running or exited); afterwards the system may give it to a stranger.
    leader_reaped: AtomicBool,
}

/// How often the survivors of a reaped leader are listed and stopped, so one that was being
/// forked during a pass is caught by the next.
const SURVIVOR_PASSES: usize = 3;
const CANNOT_STOP: &str = "Cannot stop session process.";

pub fn configure(command: &mut Command) {
    // SAFETY: setsid is async-signal-safe; no allocation or locks run between fork and exec.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

impl ProcessTree {
    pub fn attach_pty(child: &dyn portable_pty::Child) -> Result<Self> {
        Self::from_pid(
            child
                .process_id()
                .context("PTY process id is unavailable.")?,
        )
    }

    pub fn attach_child(child: &Child) -> Result<Self> {
        Self::from_pid(child.id())
    }

    fn from_pid(process: u32) -> Result<Self> {
        Ok(Self {
            session: process.try_into().context("Process id is out of range.")?,
            leader_reaped: AtomicBool::new(false),
        })
    }

    /// The owner has waited for the session leader, so its process id is free to be reused.
    pub fn leader_reaped(&self) {
        self.leader_reaped.store(true, Ordering::Release);
    }

    pub fn terminate(&self) -> Result<()> {
        if self.leader_reaped.load(Ordering::Acquire) {
            return self.terminate_survivors();
        }
        // Listed before the group signal, so a process that left the group is still found.
        let members = self.live_session_processes();
        let group = group_outcome(signal(-self.session));
        let live = members?;
        // Whatever the group signal did, each member is still tried by its own id.
        let each = stop_each(&live, signal);
        group.and(each).context(CANNOT_STOP)
    }

    /// Stop what outlived a reaped leader, without ever signalling by the leader's id: a group
    /// signal to a number the system has handed to someone else would kill a stranger.
    fn terminate_survivors(&self) -> Result<()> {
        let mut stopped = Ok(());
        for _ in 0..SURVIVOR_PASSES {
            let live = self.live_session_processes()?;
            let Some(members) = survivors(self.session, &live) else {
                tracing::warn!(
                    target: "orin::process",
                    session = self.session,
                    "The session's id was reused by another process; nothing was signalled"
                );
                return Ok(());
            };
            if members.is_empty() {
                return Ok(());
            }
            // Only the last pass's failure counts: an earlier one may have been stopped since.
            stopped = stop_each(members, signal);
        }
        stopped.context(CANNOT_STOP)
    }

    /// How many processes of the tree run now, the first one included.
    pub fn process_count(&self) -> Result<usize> {
        Ok(self.live_session_processes()?.len())
    }

    /// Processes in this session that are still running; exited (zombie) ones are left out.
    fn live_session_processes(&self) -> Result<Vec<libc::pid_t>> {
        members::live_processes_in(self.session).context("Cannot enumerate session processes.")
    }
}

/// The processes to stop once the leader of `session` has been reaped, out of the `live`
/// processes whose session has that number. `None` when one of them has the leader's own id:
/// the reaped leader can't be running, so the id was reused and that session isn't ours.
/// While any of our processes is alive the system keeps the id reserved, so otherwise every
/// live process there is one of ours.
fn survivors(session: libc::pid_t, live: &[libc::pid_t]) -> Option<&[libc::pid_t]> {
    (!live.contains(&session)).then_some(live)
}

/// What a group signal's result means for stopping the session. macOS refuses (EPERM) to
/// signal a group whose members have all exited but are not yet reaped, and members can exit
/// between being listed and the signal, so a refusal is no failure here: every member listed
/// as running is still signalled by its own id, and a real refusal shows up there.
fn group_outcome(group: io::Result<()>) -> io::Result<()> {
    match group {
        Err(error) if error.raw_os_error() == Some(libc::EPERM) => Ok(()),
        other => other,
    }
}

/// SIGKILL a process, or a group when negative; one that is already gone is not an error.
fn signal(process: libc::pid_t) -> io::Result<()> {
    // SAFETY: the pid or group belongs to this owned process session.
    if unsafe { libc::kill(process, libc::SIGKILL) } == -1 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::ESRCH) {
            return Err(error);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
