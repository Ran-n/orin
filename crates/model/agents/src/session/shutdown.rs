/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 12:53:05.210552
+ Revised: 	2026/12/02 16:35:24.791481
*/

//! Stopping a session: wake the engine, end the adapter, join its workers, then record the stop
//! and delete the images it sent.

use super::*;
use std::time::Instant;

impl AgentSession {
    /// Stop the adapter and join its workers on this thread, all within the shared limit. Closing the
    /// owning app must also call this. Once its processes are ended this does nothing; until then
    /// each call (the drop's too) tries again.
    pub fn stop(&mut self) -> Result<()> {
        if self.ended {
            return Ok(());
        }
        self.shutdown.store(true, Ordering::Release);
        self.wake_engine();
        let termination = self.tree.terminate();
        self.ended = termination.is_ok();
        let panicked = self.join_workers();
        self.mark_stopped();
        // The engine that writes them has ended: the conversation closes with its images.
        for folder in &self.images {
            folder.remove();
        }
        if let Err(error) = &termination {
            tracing::error!(target: "orin::agents", %error, "agent processes could not be ended");
        }
        ensure!(!panicked, "An agent worker panicked during shutdown.");
        termination?;
        Ok(())
    }

    /// Wake the engine; when its queue is full it wakes anyway and sees the flag.
    fn wake_engine(&self) {
        if let Err(TrySendError::Disconnected(_)) = self.events.try_send(Event::Stop) {
            tracing::debug!(target: "orin::agents", "agent engine already ended");
        }
    }

    /// Join every worker, all by one deadline; `true` when one of them panicked.
    fn join_workers(&mut self) -> bool {
        let deadline = Instant::now() + orin_process::WORKER_JOIN_LIMIT;
        let mut panicked = false;
        for worker in self.workers.drain(..) {
            let left = deadline.saturating_duration_since(Instant::now());
            let joined = orin_process::join_within(worker, left);
            panicked |= joined == orin_process::Joined::Panicked;
        }
        panicked
    }

    /// Stopped unless the session already failed, which the failure stays visible for.
    fn mark_stopped(&self) {
        let mut state = lock(&self.state);
        if state.status != AgentStatus::Failed {
            state.status = AgentStatus::Stopped;
        }
        state.end_turn();
        state.pending_permissions.clear();
    }
}

impl Drop for AgentSession {
    fn drop(&mut self) {
        if let Err(error) = self.stop() {
            tracing::error!(%error, "agent shutdown failed");
        }
    }
}
