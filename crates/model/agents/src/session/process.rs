/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 02:28:17.281972
+ Revised: 	2026/12/10 00:35:22.322221
*/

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// A process that runs for a minute unless it is ended.
    fn long_child() -> Child {
        #[cfg(windows)]
        let mut command = {
            let mut command = Command::new("ping");
            command.args(["-n", "60", "127.0.0.1"]);
            command
        };
        #[cfg(unix)]
        let mut command = {
            let mut command = Command::new("sleep");
            command.arg("60");
            command
        };
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        orin_process::configure(&mut command);
        command.spawn().unwrap()
    }

    #[test]
    fn regression_an_adapter_that_cannot_be_supervised_is_stopped_and_reaped() {
        let mut child = long_child();
        stop_unsupervised(&mut child);
        // Reaped: the status is already known, so nothing is left running.
        assert!(child.try_wait().unwrap().is_some());
    }
}
