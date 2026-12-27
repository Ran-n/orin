/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:37.701786
+ Revised: 	2026/12/27 03:43:36.216457
*/

//! Stopping the adapter and everything it started.

use super::*;

impl Engine {
    pub(super) fn cleanup(&mut self) {
        self.shutdown.store(true, Ordering::Release);
        self.cleaned = true;
        // Stops the adapter too; the thread waiting on it reaps it.
        if let Err(error) = self.tree.terminate() {
            tracing::error!(%error, "failed to terminate agent processes");
        }
        let mut state = lock(&self.state);
        // Reached by unwinding, nothing else says why the session ended.
        if std::thread::panicking() {
            state.fail(adapter::engine_panicked().into());
        }
        if state.status != AgentStatus::Failed {
            state.status = AgentStatus::Stopped;
        }
        state.end_turn();
        state.pending_permissions.clear();
        drop(state);
        orin_process::wake::signal();
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        if !self.cleaned {
            self.cleanup();
        }
    }
}
