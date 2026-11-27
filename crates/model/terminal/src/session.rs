// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:13:52.069077
//+ Revised: 	2026/11/26 15:30:43.815238
// -----------------------------------------------------------------------------

//! One shell on a PTY: what the window writes to it, reads from it, and how it is stopped.
//!
//! Doesn't own: the threads' work (`reader.rs`, `worker.rs`) or the screen they fill (`screen.rs`).

use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{SyncSender, TrySendError},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

use anyhow::{Result, bail, ensure};
use portable_pty::ChildKiller;

use super::{
    TerminalSnapshot,
    process_tree::ProcessTree,
    screen::{SharedScreen, lock, validate_size},
    worker::Command,
};
use orin_process::{Joined, WORKER_JOIN_LIMIT, join_within};

mod pty;
mod spawn;
#[cfg(test)]
mod tests;

const QUEUE_CAPACITY: usize = 32;
const BUSY: &str = "Terminal input is busy; retry when it has caught up.";
/// The most input one write may carry; longer input is sent in several.
pub const MAX_WRITE_BYTES: usize = 65_536;

/// How long `stop()` waits for the output reader. Its output ends only once the console host
/// exits, which can take over a minute (see the worker's `close_console`); by then the shell is
/// gone and its last output no longer matters, so quitting waits only briefly.
const OUTPUT_JOIN_LIMIT: Duration = Duration::from_millis(500);

/// Owns a PTY and its threads. Drop synchronously stops and reaps this process tree.
pub struct Session {
    commands: SyncSender<Command>,
    screen: SharedScreen,
    shutdown: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
    tree: Arc<ProcessTree>,
    killer: Box<dyn ChildKiller + Send + Sync>,
    controller: Option<JoinHandle<()>>,
    reader: Option<JoinHandle<()>>,
    /// The shell's own process, for tests that check it ends.
    #[cfg_attr(
        not(feature = "test-support"),
        expect(dead_code, reason = "read only by tests, through `process_id`")
    )]
    process_id: Option<u32>,
    /// The shell's processes were ended; until they are, each stop tries again.
    ended: bool,
}

impl Session {
    /// Enqueue input without blocking; callers can retry a full queue.
    pub fn write(&self, bytes: &[u8]) -> Result<()> {
        ensure!(self.try_write(bytes)?, BUSY);
        Ok(())
    }

    /// False means backpressure: retain these bytes and retry without losing input.
    pub fn try_write(&self, bytes: &[u8]) -> Result<bool> {
        ensure!(
            bytes.len() <= MAX_WRITE_BYTES,
            "Terminal input exceeds {MAX_WRITE_BYTES} bytes; send smaller chunks."
        );
        if bytes.is_empty() {
            return Ok(true);
        }
        self.try_enqueue(Command::Write(bytes.to_vec()))
    }

    /// Resize without blocking; callers can retry a full queue.
    pub fn resize(&self, rows: u16, cols: u16) -> Result<()> {
        ensure!(self.try_resize(rows, cols)?, BUSY);
        Ok(())
    }

    /// False means the input queue is full right now: keep the size and ask again later.
    pub fn try_resize(&self, rows: u16, cols: u16) -> Result<bool> {
        validate_size(rows, cols)?;
        if !self.running.load(Ordering::Acquire) {
            lock(&self.screen).resize(rows, cols)?;
            return Ok(true);
        }
        self.try_enqueue(Command::Resize(rows, cols))
    }

    /// Positive lines show older output; negative lines return towards the live screen.
    pub fn scroll(&self, lines: i32) -> Result<()> {
        lock(&self.screen).scroll(lines);
        Ok(())
    }

    pub fn snapshot(&self) -> TerminalSnapshot {
        lock(&self.screen).snapshot()
    }

    /// Changes whenever [`Self::snapshot`] would; an idle check compares this instead.
    pub fn generation(&self) -> u64 {
        lock(&self.screen).generation()
    }

    /// Whether the shell runs no program of its own, so what is typed reaches its prompt; an
    /// error when its processes can't be counted.
    pub fn is_idle(&self) -> Result<bool> {
        Ok(self.tree.process_count()? <= 1)
    }

    /// The shell's own process, for tests that check it ends.
    #[cfg(feature = "test-support")]
    pub fn process_id(&self) -> Option<u32> {
        self.process_id
    }

    fn try_enqueue(&self, command: Command) -> Result<bool> {
        ensure!(
            self.running.load(Ordering::Acquire) && !self.shutdown.load(Ordering::Acquire),
            "This terminal session has ended."
        );
        match self.commands.try_send(command) {
            Ok(()) => Ok(true),
            Err(TrySendError::Full(_)) => Ok(false),
            Err(TrySendError::Disconnected(_)) => bail!("This terminal session has ended."),
        }
    }

    /// Stop the shell and its processes on this thread, waiting no longer than the shared limits.
    /// The final screen remains available.
    pub fn stop(&mut self) -> Result<()> {
        self.stop_by(Instant::now() + WORKER_JOIN_LIMIT + OUTPUT_JOIN_LIMIT)
    }

    /// [`Session::stop`], waiting no later than `deadline`: a caller with several things to stop
    /// shares one deadline among them. Once the shell's processes are ended this does nothing;
    /// until then each call (the drop's too) tries again.
    pub fn stop_by(&mut self, deadline: Instant) -> Result<()> {
        if self.ended {
            return Ok(());
        }
        tracing::debug!(target: "orin::terminal", "stopping the terminal session");
        self.shutdown.store(true, Ordering::Release);
        self.wake_for_stop();
        let started = Instant::now();
        let termination = self.terminate();
        self.ended = termination.is_ok();
        let control = join(self.controller.take(), left(deadline));
        tracing::debug!(target: "orin::terminal", took = ?started.elapsed(), "terminal control worker joined");
        let read = join(self.reader.take(), left(deadline).min(OUTPUT_JOIN_LIMIT));
        tracing::debug!(target: "orin::terminal", took = ?started.elapsed(), "terminal output worker joined");
        // Said here: a worker's panic below is returned first, and would leave it unmentioned.
        if let Err(error) = &termination {
            tracing::error!(target: "orin::terminal", %error, "the shell's processes could not be ended");
        }
        ensure_not_panicked(control, "Terminal control worker panicked.")?;
        ensure_not_panicked(read, "Terminal output worker panicked.")?;
        termination?;
        tracing::info!("terminal session stopped");
        Ok(())
    }

    /// Wake the worker; when its queue is full it wakes anyway and sees the flag.
    fn wake_for_stop(&self) {
        if let Err(TrySendError::Disconnected(_)) = self.commands.try_send(Command::Stop) {
            tracing::debug!(target: "orin::terminal", "terminal worker already ended");
        }
    }

    /// Stop everything the shell started, even once the shell itself has exited: what it left
    /// running is still in its tree. Only a running shell is killed by its own id, which an exited
    /// one may have handed to another process.
    fn terminate(&mut self) -> Result<()> {
        let result = self.tree.terminate();
        if self.running.load(Ordering::Acquire)
            && let Err(error) = self.killer.kill()
        {
            tracing::debug!(%error, "terminal child may already have exited");
        }
        result
    }
}

fn left(deadline: Instant) -> Duration {
    deadline.saturating_duration_since(Instant::now())
}

fn join(worker: Option<JoinHandle<()>>, limit: Duration) -> Option<Joined> {
    worker.map(|worker| join_within(worker, limit))
}

fn ensure_not_panicked(joined: Option<Joined>, message: &'static str) -> Result<()> {
    ensure!(joined != Some(Joined::Panicked), message);
    Ok(())
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Err(error) = self.stop() {
            tracing::error!(%error, "terminal shutdown failed");
        }
    }
}
