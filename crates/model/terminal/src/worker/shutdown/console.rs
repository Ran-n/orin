// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:04:13.204812
//+ Revised: 	2026/11/26 16:19:25.179969
// -----------------------------------------------------------------------------

//! Letting go of a stopped shell's console without waiting for it.
//!
//! Before Windows 11 24H2, `ClosePseudoConsole` waits until the console host exits, and a process
//! still attached to the console can hold that up for over a minute (seen in the launch soak,
//! 2026-11-21). The host itself waits at its start until the cursor position it asks for is
//! answered, and spins if its input closes first. So the console closes on a thread of its own,
//! while another goes on answering until the host has ended. Doesn't own: stopping the processes
//! attached to the console (`shutdown.rs`).

use std::{
    io::Write,
    sync::{Arc, Mutex, PoisonError, mpsc::Receiver},
    time::Instant,
};

/// Work handed to a closing thread.
type Work = Box<dyn FnOnce() + Send>;

/// The thread that closes a stopped session's pseudo-console.
const CLOSER_THREAD: &str = "orin-pty-close";
/// The thread that answers the console host until it ends.
#[cfg(windows)]
const ANSWER_THREAD: &str = "orin-pty-answer";

/// Answer the console host's queries until its output ends, then close its input.
#[cfg(windows)]
pub(super) fn release_input(writer: Box<dyn Write + Send>, replies: Receiver<Vec<u8>>) {
    release_input_with(writer, replies, |work| spawn_named(ANSWER_THREAD, work));
}

/// [`release_input`], with the answering thread started by `spawn`. When it can't start, the input
/// is leaked rather than closed here: the host spins once its input closes before it ends.
#[cfg(any(windows, test))]
fn release_input_with(
    writer: impl Write + Send + 'static,
    replies: Receiver<Vec<u8>>,
    spawn: impl FnOnce(Work) -> std::io::Result<()>,
) {
    let answer = |(writer, replies): (_, Receiver<Vec<u8>>)| answer_until_ended(writer, &replies);
    hand_off((writer, replies), spawn, answer);
}

/// Nothing stands between Orin and the shell here, and the shell is already stopped.
#[cfg(not(windows))]
pub(super) fn release_input(writer: Box<dyn Write + Send>, replies: Receiver<Vec<u8>>) {
    drop((writer, replies));
}

/// Write each reply until the output reader, which sends them, has ended.
#[cfg(any(windows, test))]
fn answer_until_ended(mut writer: impl Write, replies: &Receiver<Vec<u8>>) {
    for reply in replies {
        if let Err(error) = writer.write_all(&reply).and_then(|()| writer.flush()) {
            tracing::debug!(target: "orin::terminal", %error, "the console host ended before its query was answered");
            return;
        }
    }
}

/// Drop `value` on a thread of its own, without waiting, and log how long it took. See
/// [`drop_with`] for what happens when no thread can start.
pub(super) fn drop_in_background<T: Send + 'static>(value: T, done: &'static str) {
    drop_with(value, done, |work| spawn_named(CLOSER_THREAD, work));
}

/// Hand `value` to `spawn` to be dropped on the thread it starts. When that thread can't start,
/// `value` is leaked instead of dropped here: dropping a pseudo-console on this thread would wait
/// for the console host, which is what the closing thread exists to avoid.
fn drop_with<T: Send + 'static>(
    value: T,
    done: &'static str,
    spawn: impl FnOnce(Work) -> std::io::Result<()>,
) {
    hand_off(value, spawn, move |value| {
        let started = Instant::now();
        drop(value);
        tracing::debug!(target: "orin::terminal", took = ?started.elapsed(), "{done}");
    });
}

/// Run `work` with `value` on the thread `spawn` starts. When it can't start, `value` is leaked,
/// never dropped here: what it holds is what must not be closed on this thread.
fn hand_off<T: Send + 'static>(
    value: T,
    spawn: impl FnOnce(Work) -> std::io::Result<()>,
    work: impl FnOnce(T) + Send + 'static,
) {
    let slot = Arc::new(Mutex::new(Some(value)));
    let handed = Arc::clone(&slot);
    let run = Box::new(move || {
        if let Some(value) = take(&handed) {
            work(value);
        }
    });
    if let Err(error) = spawn(run) {
        tracing::warn!(target: "orin::terminal", %error, "a closing thread could not start; the console is leaked rather than waited for");
        if let Some(value) = take(&slot) {
            std::mem::forget(value);
        }
    }
}

fn spawn_named(name: &str, work: Work) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name(name.into())
        .spawn(work)
        .map(drop)
}

/// What `slot` holds, leaving it empty.
fn take<T>(slot: &Mutex<Option<T>>) -> Option<T> {
    slot.lock().unwrap_or_else(PoisonError::into_inner).take()
}

#[cfg(test)]
mod tests;
