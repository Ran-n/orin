// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:28:17.281972
//+ Revised: 	2026/11/24 07:47:26.654488
// -----------------------------------------------------------------------------

//! The adapter process: started under a process tree that can stop all of it, and waited on by
//! a thread of its own that tells the engine when it exits.

use super::*;
use std::process::Child;

const UNWATCHED: &str =
    "Orin lost track of the agent's adapter, so the session ended. Start a new session.";

/// Start the adapter with piped streams, under a process tree that can stop all of it.
pub(super) fn launch(command: &mut Command, cwd: &Path) -> Result<(Child, Arc<ProcessTree>)> {
    command
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    orin_process::configure(command);
    let mut child = command
        .spawn()
        .context("Cannot launch the ACP adapter. Check its installation.")?;
    match ProcessTree::attach_child(&child) {
        Ok(tree) => Ok((child, Arc::new(tree))),
        Err(error) => {
            stop_unsupervised(&mut child);
            Err(error)
        }
    }
}

/// An adapter that couldn't be supervised is not left running.
fn stop_unsupervised(child: &mut Child) {
    if let Err(error) = child.kill() {
        tracing::warn!(%error, "unsupervised agent could not be stopped");
    }
    if let Err(error) = child.wait() {
        tracing::error!(%error, "unsupervised agent could not be reaped");
    }
}

/// Wait on the adapter on a thread of its own, so the engine sleeps until it hears of the exit.
pub(super) fn watch_exit(
    mut child: Child,
    tree: Arc<ProcessTree>,
    events: mpsc::SyncSender<Event>,
    shutdown: Arc<AtomicBool>,
) {
    let exit = match child.wait() {
        Ok(status) => Event::Exited(status.code()),
        Err(error) => {
            tracing::error!(%error, "the adapter process could not be watched");
            Event::TransportError(UNWATCHED.into())
        }
    };
    tree.leader_reaped();
    transport::send(&events, &shutdown, exit);
}
