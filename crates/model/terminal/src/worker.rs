// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:13:52.229635
//+ Revised: 	2026/11/27 00:46:28.506628
// -----------------------------------------------------------------------------

//! The thread that controls a shell: it writes input, resizes the PTY, answers the shell's
//! terminal queries, and notices the shell's exit. It sleeps until one of those arrives on its
//! command channel; nothing wakes it on a timer.

mod shutdown;
#[cfg(test)]
mod tests;
mod waiter;

pub(crate) use waiter::watch_exit;

use std::{
    io::Write,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::Receiver,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

use anyhow::{Result, bail};
use portable_pty::{ChildKiller, MasterPty, PtySize};

use super::{
    process_tree::ProcessTree,
    screen::{SharedScreen, lock},
};

/// How long a failed write waits for the shell's exit it may come from.
const EXIT_GRACE: Duration = Duration::from_millis(500);

/// A PTY of `rows` by `cols` cells; Orin doesn't report a size in pixels.
pub(super) fn pty_size(rows: u16, cols: u16) -> PtySize {
    PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    }
}

pub(super) enum Command {
    Write(Vec<u8>),
    Resize(u16, u16),
    /// Answers to the shell's queries are waiting in the reply queue.
    Replies,
    /// The shell exited with this code (from the thread waiting on it).
    Exited(u32),
    /// Waiting on the shell failed.
    WaitFailed(String),
    /// The session is stopping.
    Stop,
}

pub(super) struct Worker {
    pub killer: Box<dyn ChildKiller + Send + Sync>,
    /// The thread blocked on the shell's exit; it sends [`Command::Exited`].
    pub waiter: Option<JoinHandle<()>>,
    pub writer: Box<dyn Write + Send>,
    /// Replies to the shell's terminal queries, from the output reader.
    pub replies: Receiver<Vec<u8>>,
    /// Taken when the session stops, to close the pseudo-console.
    pub master: Option<Box<dyn MasterPty + Send>>,
    pub tree: Arc<ProcessTree>,
    pub screen: SharedScreen,
    pub shutdown: Arc<AtomicBool>,
    pub running: Arc<AtomicBool>,
    pub commands: Receiver<Command>,
    pub reaped: bool,
}

impl Worker {
    pub(super) fn run(mut self) {
        let result = self.control_loop();
        if let Err(error) = result {
            tracing::error!(%error, "terminal worker failed");
            lock(&self.screen).set_error(format!("Terminal failed: {error}"));
        }
        self.cleanup();
    }

    fn control_loop(&mut self) -> Result<()> {
        while !self.shutdown.load(Ordering::Acquire) {
            let Ok(command) = self.commands.recv() else {
                break;
            };
            if let Err(error) = self.answer_queries() {
                return self.failed_unless_exited(error);
            }
            match command {
                Command::Exited(code) => {
                    self.exited(code);
                    break;
                }
                Command::WaitFailed(message) => {
                    self.lost();
                    bail!("Cannot watch the shell: {message}");
                }
                Command::Stop => break,
                command => {
                    if let Err(error) = self.handle(command) {
                        return self.failed_unless_exited(error);
                    }
                }
            }
        }
        Ok(())
    }

    /// A write or resize failed. When the shell just exited, its exit is on its way and says
    /// how it ended; a stop or a lost shell is taken as it comes; otherwise the failure is what to
    /// show.
    fn failed_unless_exited(&mut self, error: anyhow::Error) -> Result<()> {
        let until = Instant::now() + EXIT_GRACE;
        while let Some(left) = until.checked_duration_since(Instant::now()) {
            match self.commands.recv_timeout(left) {
                Ok(Command::Exited(code)) => {
                    tracing::debug!(%error, "a write failed as the shell exited");
                    self.exited(code);
                    return Ok(());
                }
                // The session is stopping: the stop takes it from here, and nothing failed.
                Ok(Command::Stop) => return Ok(()),
                Ok(Command::WaitFailed(message)) => {
                    self.lost();
                    bail!("Cannot watch the shell: {message}");
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        Err(error)
    }

    fn answer_queries(&mut self) -> Result<()> {
        while let Ok(reply) = self.replies.try_recv() {
            self.write(&reply)?;
        }
        Ok(())
    }

    fn handle(&mut self, command: Command) -> Result<()> {
        match command {
            Command::Write(bytes) => self.write(&bytes)?,
            Command::Resize(rows, cols) => {
                if let Some(master) = &self.master {
                    master.resize(pty_size(rows, cols))?;
                }
                lock(&self.screen).resize(rows, cols)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.writer.write_all(bytes)?;
        self.writer.flush()?;
        Ok(())
    }

    /// The shell can't be waited on: the system no longer holds it as Orin's child, and no exit
    /// will be reported, so none is waited for.
    fn lost(&mut self) {
        self.reaped = true;
        self.tree.leader_reaped();
        lock(&self.screen).mark_stopped();
    }

    fn exited(&mut self, code: u32) {
        self.reaped = true;
        self.tree.leader_reaped();
        lock(&self.screen).mark_exited(code);
        tracing::info!(exit_code = code, "terminal process exited");
    }
}

impl Drop for Worker {
    /// A worker dropped before it ran (its thread didn't start) still stops the shell, once.
    fn drop(&mut self) {
        if self.running.load(Ordering::Acquire) {
            self.cleanup();
        }
    }
}
