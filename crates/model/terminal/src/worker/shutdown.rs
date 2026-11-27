// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:42.384187
//+ Revised: 	2026/11/25 19:50:56.198808
// -----------------------------------------------------------------------------

//! Stopping a shell and its processes, and collecting its exit status once it is gone.
//!
//! Doesn't own: waiting for the worker itself (`session.rs`), or closing the console (`console`).

mod console;

use std::{sync::atomic::Ordering, sync::mpsc::RecvTimeoutError, time::Instant};

use orin_process::{Joined, WORKER_JOIN_LIMIT, join_within};

use super::{Command, Worker};
use crate::screen::lock;

impl Worker {
    pub(super) fn cleanup(&mut self) {
        self.shutdown.store(true, Ordering::Release);
        // One deadline for the whole stop: its steps wait for the same exit.
        let deadline = Instant::now() + WORKER_JOIN_LIMIT;
        tracing::debug!(target: "orin::terminal", "stopping the terminal's processes");
        if let Err(error) = self.tree.terminate() {
            tracing::error!(%error, "failed to terminate terminal descendants");
            lock(&self.screen).set_error(format!("Could not stop all session processes: {error}"));
        }
        // Before waiting for the shell: a shell stopped while it attaches to its console can't
        // finish ending until the console host gets on.
        tracing::debug!(target: "orin::terminal", "closing the terminal's console");
        self.close_console();
        if !self.reaped {
            tracing::debug!(target: "orin::terminal", "waiting for the terminal process to exit");
            self.reap(deadline);
        }
        self.join_waiter(deadline);
        self.running.store(false, Ordering::Release);
        tracing::debug!(target: "orin::terminal", "terminal worker finished");
    }

    fn join_waiter(&mut self, deadline: Instant) {
        let left = deadline.saturating_duration_since(Instant::now());
        if let Some(waiter) = self.waiter.take()
            && join_within(waiter, left) == Joined::Panicked
        {
            tracing::error!("terminal exit watcher panicked");
        }
    }

    /// Let go of the console without waiting for it (see [`console`]).
    fn close_console(&mut self) {
        let (_, no_replies) = std::sync::mpsc::sync_channel(0);
        let writer = std::mem::replace(&mut self.writer, Box::new(std::io::sink()));
        let replies = std::mem::replace(&mut self.replies, no_replies);
        console::release_input(writer, replies);
        if let Some(master) = self.master.take() {
            console::drop_in_background(master, "pseudo-console closed");
        }
    }

    /// Stop the shell itself and collect its exit status from the waiting thread.
    fn reap(&mut self, deadline: Instant) {
        if let Err(error) = self.killer.kill() {
            tracing::debug!(%error, "terminal child may already have exited");
        }
        match self.wait_for_exit(deadline) {
            Ok(code) => self.exited(code),
            Err(message) => {
                let mut screen = lock(&self.screen);
                screen.set_error(message);
                // Nobody is left to report the exit, and a shell shown running keeps a new one
                // from starting in its place.
                screen.mark_stopped();
            }
        }
    }

    /// The shell's exit code from the command channel, or why it could not be learned.
    fn wait_for_exit(&self, deadline: Instant) -> Result<u32, String> {
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.commands.recv_timeout(left) {
                Ok(Command::Exited(code)) => return Ok(code),
                Ok(Command::WaitFailed(message)) => {
                    return Err(format!("Could not reap terminal process: {message}"));
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                    tracing::error!("terminal process did not exit after being stopped");
                    return Err("Could not reap terminal process.".to_owned());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
