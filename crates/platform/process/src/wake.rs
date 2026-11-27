// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:36:44.005398
//+ Revised: 	2026/11/25 19:51:01.379522
// -----------------------------------------------------------------------------

//! Waking the window when a worker has news, so the window sleeps instead of checking on a timer.
//!
//! The window listens once; every worker that publishes new state (terminal output, an agent's
//! event, a finished background job, a change on disk) calls [`signal`] after publishing it.
//! Signals coalesce: however many arrive before the window runs, it wakes once and reads them
//! all. With nobody listening (headless tests, tools) a signal does nothing.

use std::sync::{Mutex, MutexGuard};

static LISTENER: Mutex<Option<async_channel::Sender<()>>> = Mutex::new(None);

fn listener() -> MutexGuard<'static, Option<async_channel::Sender<()>>> {
    LISTENER.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// Start listening for news, replacing an earlier listener; the window awaits the receiver.
pub fn listen() -> async_channel::Receiver<()> {
    let (sender, receiver) = async_channel::bounded(1);
    *listener() = Some(sender);
    receiver
}

/// Tell the window something changed. Never blocks.
pub fn signal() {
    let Some(sender) = listener().clone() else {
        return;
    };
    match sender.try_send(()) {
        // A full queue already holds a wake-up the window hasn't taken.
        Ok(()) | Err(async_channel::TrySendError::Full(())) => {}
        Err(async_channel::TrySendError::Closed(())) => {
            tracing::debug!(target: "orin::wake", "news arrived after the window closed");
        }
    }
}
