// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:42.733270
//+ Revised: 	2026/11/18 13:03:42.733270
// -----------------------------------------------------------------------------

//! Waiting on the shell's exit on a thread of its own, and telling the worker when it comes.

use std::sync::mpsc::SyncSender;
use std::thread::JoinHandle;

use anyhow::{Context, Result};
use portable_pty::Child;

use super::Command;

/// Wait on the shell on a thread of its own and tell the worker when it exits.
pub(crate) fn watch_exit(
    mut child: Box<dyn Child + Send + Sync>,
    commands: SyncSender<Command>,
) -> Result<JoinHandle<()>> {
    let watch = move || {
        let exit = match child.wait() {
            Ok(status) => Command::Exited(status.exit_code()),
            Err(error) => Command::WaitFailed(error.to_string()),
        };
        // The worker may already be gone after a stop; it reaped the shell another way.
        if commands.send(exit).is_err() {
            tracing::debug!(target: "orin::terminal", "terminal exit noticed after the worker ended");
        }
    };
    std::thread::Builder::new()
        .name("orin-pty-wait".into())
        .spawn(watch)
        .context("Cannot watch the terminal process.")
}
