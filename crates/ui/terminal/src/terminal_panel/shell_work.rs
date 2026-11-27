// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 16:03:00.110755
//+ Revised: 	2026/11/26 16:19:25.288933
// -----------------------------------------------------------------------------

//! The shell work done off the UI thread (starting, stopping, asking whether it is busy), and
//! what the panel says when a command can't be typed.

use orin_process::{outcome, own_thread};
use orin_terminal::Session;
use std::{
    ffi::OsStr,
    path::Path,
    sync::{Arc, Mutex},
};

/// The size a shell starts at, before its pane is measured.
const START_ROWS: u16 = 24;
const START_COLUMNS: u16 = 80;
const STOP_FAILED: &str = "The shell could not stop cleanly. Close Orin before starting more work.";
/// The thread that stops a shell nothing shows any more.
const STOPPER_THREAD: &str = "orin-shell-stop";

pub(super) fn stop_session(session: &Mutex<Session>) -> Result<(), String> {
    let mut session = session.lock().unwrap_or_else(|poison| poison.into_inner());
    let stopped = outcome("shell stop", || session.stop());
    stopped
        .map_err(Into::into)
        .flatten()
        .map_err(|error: anyhow::Error| {
            tracing::error!(%error, "Shell stop failed");
            STOP_FAILED.into()
        })
}

/// Stop a shell nothing shows any more, which can take seconds: on a thread of its own, not on the
/// UI thread, where the last one to drop a session stops it, and not as a job, which a full queue
/// hands back here. When no thread can start, it is stopped here, holding up the window as its
/// drop would, but a failure is reported and the shell doesn't outlive its terminal.
pub(super) fn stop_in_background(session: Arc<Mutex<Session>>) {
    let stopping = move || {
        if let Err(message) = stop_session(&session) {
            tracing::error!(target: "orin::terminal", message, "a replaced shell could not be stopped");
        }
    };
    own_thread::run_on_own_thread(STOPPER_THREAD, stopping);
}

/// Whether the shell runs nothing of its own, or why that couldn't be found out.
pub(super) fn shell_idle(session: &Mutex<Session>) -> anyhow::Result<bool> {
    let session = session
        .lock()
        .map_err(|_| anyhow::anyhow!("the terminal session is broken"))?;
    session.is_idle()
}

/// Why `line` was not typed, and what to do instead; `None` when it may be typed.
pub(super) fn not_typed_because(idle: anyhow::Result<bool>, line: &str) -> Option<String> {
    let line = line.trim_end();
    match idle {
        Ok(true) => None,
        Ok(false) => Some(format!(
            "The terminal is running a program. Run {line} there once it ends."
        )),
        Err(error) => {
            tracing::warn!(target: "orin::terminal", %error, "whether the shell is busy is unknown");
            Some(format!(
                "Orin couldn't tell whether the terminal is running a program, so it typed nothing. Run {line} there yourself."
            ))
        }
    }
}

/// Start a shell, or say why not: the panel waits for an answer even when starting panics.
pub(super) fn spawn_shell(root: &Path, tools: Option<&OsStr>) -> anyhow::Result<Session> {
    outcome("shell start", || {
        Session::spawn_shell_in_path(root, START_ROWS, START_COLUMNS, tools)
    })?
}

/// What to do with `line`, asked for while the shell still starts for another command.
pub(super) fn starting_for_another(line: &str) -> String {
    let line = line.trim_end();
    format!("The terminal is starting for another command. Run {line} there once that one ends.")
}
