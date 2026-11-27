// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:20.373600
//+ Revised: 	2026/11/18 14:51:06.659435
// -----------------------------------------------------------------------------

//! Answering the shell's terminal queries: parsing each read into the screen, and handing the replies
//! to the input writer without ever waiting for it.

use crate::{
    queries::QueryResponder,
    screen::{SharedScreen, lock},
    worker::Command,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{SyncSender, TrySendError},
};

/// Tell the worker answers are waiting. A full queue wakes it anyway, and it answers every
/// waiting reply when it does.
pub(super) fn wake_worker(wake: &SyncSender<Command>) {
    if let Err(TrySendError::Disconnected(_)) = wake.try_send(Command::Replies) {
        tracing::debug!(target: "orin::terminal", "terminal worker ended before answering a query");
    }
}

/// Hand the answers to the input writer, without ever waiting for it; whether any were queued.
pub(super) fn send_reply(
    replies: &SyncSender<Vec<u8>>,
    reply: Vec<u8>,
    screen: &SharedScreen,
    shutdown: &AtomicBool,
) -> bool {
    if reply.is_empty() {
        return false;
    }
    match replies.try_send(reply) {
        Ok(()) => true,
        Err(error) => {
            report_unsent_reply(error, screen, shutdown);
            false
        }
    }
}

fn report_unsent_reply(error: TrySendError<Vec<u8>>, screen: &SharedScreen, shutdown: &AtomicBool) {
    match error {
        // The program asks faster than it reads the answers; the newest answers
        // are dropped rather than held in memory without limit.
        TrySendError::Full(_) => {
            tracing::debug!(target: "orin::terminal", "terminal query reply dropped: the shell isn't reading input");
        }
        TrySendError::Disconnected(_) if shutdown.load(Ordering::Acquire) => {}
        TrySendError::Disconnected(_) => {
            lock(screen).set_error("Cannot answer the shell's terminal query.".into());
        }
    }
}

/// Parse one read into the screen and collect the replies to the queries in it. Each query is
/// answered with the cursor where the output had put it at that query, not at the read's end.
pub(super) fn process_chunk(
    screen: &SharedScreen,
    queries: &mut QueryResponder,
    chunk: &[u8],
) -> Vec<u8> {
    let mut state = lock(screen);
    let mut replies = Vec::new();
    let mut parsed = 0;
    for (index, byte) in chunk.iter().enumerate() {
        if let Some(query) = queries.feed(*byte) {
            state.feed(&chunk[parsed..=index]);
            parsed = index + 1;
            replies.extend(query.reply(state.cursor()));
        }
    }
    state.process(&chunk[parsed..]);
    replies
}
