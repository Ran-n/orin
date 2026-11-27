// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:09:49.640155
//+ Revised: 	2026/11/26 16:19:25.125640
// -----------------------------------------------------------------------------

//! The steps of a quit, each on a thread of its own and all held to one deadline, so however long
//! one of them blocks, Orin still exits in time. Each step is logged when it starts as well as
//! when it ends, so a quit that was cut off shows which step held it.

use orin_process::own_thread::{Spawn, Work, spawn_thread};
use std::{
    sync::{
        Arc, Mutex, PoisonError,
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    time::Instant,
};

/// What becomes of a step whose thread can't be started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unstarted {
    /// Left out: it could block, and the quit must end in time. What it holds is never dropped,
    /// since dropping a session stops it and waits; it ends with the process.
    Skipped,
    /// Run on the quitting thread instead: it is quick, and losing it loses data.
    RunHere,
}

/// One thing to stop or save while quitting.
pub struct Step {
    name: &'static str,
    work: Work,
    unstarted: Unstarted,
}

impl Step {
    pub fn new(name: &'static str, work: impl FnOnce() + Send + 'static) -> Self {
        Self {
            name,
            work: Box::new(work),
            unstarted: Unstarted::Skipped,
        }
    }

    /// A step that runs even when no thread can be started for it, on the quitting thread: the
    /// settings save and the restart.
    pub fn must_run(name: &'static str, work: impl FnOnce() + Send + 'static) -> Self {
        Self {
            unstarted: Unstarted::RunHere,
            ..Self::new(name, work)
        }
    }

    /// Start the step; the receiver hears when it ends, and is cut off when it panics.
    fn start(self, spawn: Spawn) -> Option<(&'static str, Receiver<()>)> {
        let Self {
            name,
            work,
            unstarted,
        } = self;
        let (done, ended) = mpsc::channel();
        // Shared, so the work is still here when the thread that would take it doesn't start.
        let slot = Arc::new(Mutex::new(Some(work)));
        let taken = slot.clone();
        let started = spawn(
            format!("quit: {name}"),
            Box::new(move || {
                if let Some(work) = take(&taken) {
                    timed(name, work);
                }
                // Past the deadline nobody listens any more; nothing is left to tell.
                let _ = done.send(());
            }),
        );
        let Err(error) = started else {
            return Some((name, ended));
        };
        tracing::error!(target: "orin::exit", step = name, %error, ?unstarted, "Shutdown step could not start");
        match (unstarted, take(&slot)) {
            (Unstarted::RunHere, Some(work)) => timed(name, work),
            // Dropping it would drop what it holds, and a session's drop stops it and waits: it
            // is left for the process's end instead.
            (Unstarted::Skipped, Some(work)) => std::mem::forget(work),
            (_, None) => {}
        }
        None
    }
}

fn take(slot: &Mutex<Option<Work>>) -> Option<Work> {
    slot.lock().unwrap_or_else(PoisonError::into_inner).take()
}

/// Run the steps at once and wait for all of them, no longer than until `deadline`. A step that
/// takes longer is left to end with the process.
pub fn run_until(deadline: Instant, steps: Vec<Step>) {
    run_spawned(deadline, steps, spawn_thread);
}

/// [`run_until`], with the steps' threads started by `spawn`.
fn run_spawned(deadline: Instant, steps: Vec<Step>, spawn: Spawn) {
    let running: Vec<_> = steps
        .into_iter()
        .filter_map(|step| step.start(spawn))
        .collect();
    for (step, ended) in running {
        let left = deadline.saturating_duration_since(Instant::now());
        match ended.recv_timeout(left) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => {
                tracing::warn!(target: "orin::exit", step, "Shutdown step still running at the deadline; leaving it to exit with Orin");
            }
            Err(RecvTimeoutError::Disconnected) => {
                tracing::error!(target: "orin::exit", step, "Shutdown step panicked");
            }
        }
    }
}

/// Run `work`, logging its start and how long it took.
pub fn timed(step: &'static str, work: impl FnOnce()) {
    let started = Instant::now();
    tracing::debug!(target: "orin::exit", step, "Shutdown step started");
    work();
    tracing::debug!(target: "orin::exit", step, took = ?started.elapsed(), "Shutdown step finished");
}

#[cfg(test)]
mod tests;
