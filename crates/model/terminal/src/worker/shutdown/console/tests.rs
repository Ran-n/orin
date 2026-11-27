// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:04:13.504390
//+ Revised: 	2026/11/26 16:19:25.235343
// -----------------------------------------------------------------------------

//! Closing a stopped session's console without making the stop wait for it, and answering its
//! host meanwhile.

use std::{
    sync::mpsc::{Receiver, SyncSender, sync_channel},
    time::{Duration, Instant},
};

use super::{CLOSER_THREAD, answer_until_ended, drop_in_background, drop_with, release_input_with};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Stands in for a pseudo-console whose close blocks until `release` is sent, and reports the
/// thread it was closed on.
struct SlowClose {
    release: Receiver<()>,
    closed_on: SyncSender<Option<String>>,
}

impl Drop for SlowClose {
    fn drop(&mut self) {
        let _ = self.release.recv_timeout(Duration::from_secs(10));
        let name = std::thread::current().name().map(str::to_owned);
        let _ = self.closed_on.send(name);
    }
}

fn slow_close() -> (SlowClose, SyncSender<()>, Receiver<Option<String>>) {
    let (release, wait) = sync_channel(1);
    let (closed_on, closed) = sync_channel(1);
    let value = SlowClose {
        release: wait,
        closed_on,
    };
    (value, release, closed)
}

#[test]
fn unit_a_close_that_blocks_does_not_hold_up_the_caller() {
    let (value, release, _closed) = slow_close();
    let started = Instant::now();

    drop_in_background(value, "slow value closed");

    assert!(started.elapsed() < Duration::from_secs(1));
    release.send(()).unwrap();
}

#[test]
fn unit_the_value_is_closed_later_on_the_closer_thread() {
    let (value, release, closed) = slow_close();

    drop_in_background(value, "slow value closed");
    release.send(()).unwrap();

    let closed_on = closed.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(closed_on.as_deref(), Some(CLOSER_THREAD));
}

#[test]
fn regression_a_query_that_arrives_while_stopping_is_still_answered() {
    // The console host waits at its start for this answer; a stop used to drop it.
    let (replies, queue) = sync_channel(4);
    replies.send(b"\x1b[1;1R".to_vec()).unwrap();
    let mut written = Vec::new();
    let host = &mut written;
    std::thread::scope(|scope| {
        let answering = scope.spawn(move || answer_until_ended(host, &queue));
        replies.send(b"\x1b[0n".to_vec()).unwrap();
        // The output reader ends with the console host, and its end of the queue with it.
        drop(replies);
        answering.join().unwrap();
    });
    assert_eq!(written, b"\x1b[1;1R\x1b[0n");
}

/// A value that records when it is dropped.
struct DropFlag(Arc<AtomicBool>);

impl Drop for DropFlag {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

#[test]
fn regression_a_closer_that_cannot_start_leaks_its_value_rather_than_dropping_it_here() {
    // Dropping a pseudo-console on the caller's thread waits for the console host there.
    let dropped = Arc::new(AtomicBool::new(false));
    drop_with(DropFlag(dropped.clone()), "closed", |_work| {
        Err(std::io::Error::other("no threads left"))
    });
    assert!(!dropped.load(Ordering::SeqCst), "the caller dropped it");
}

#[test]
fn unit_a_started_closer_drops_the_value_on_its_own_thread() {
    let dropped = Arc::new(AtomicBool::new(false));
    drop_with(DropFlag(dropped.clone()), "closed", |work| {
        work();
        Ok(())
    });
    assert!(dropped.load(Ordering::SeqCst));
}

/// A console input that records when it is closed.
struct FlaggedInput(Arc<AtomicBool>);

impl std::io::Write for FlaggedInput {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Drop for FlaggedInput {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

#[test]
fn regression_an_answerer_that_cannot_start_leaks_the_input_rather_than_closing_it() {
    // The input was closed here, before the host ended, and the host spins then.
    let closed = Arc::new(AtomicBool::new(false));
    let (_replies, queue) = sync_channel(1);
    release_input_with(FlaggedInput(closed.clone()), queue, |_work| {
        Err(std::io::Error::other("no threads left"))
    });
    assert!(
        !closed.load(Ordering::SeqCst),
        "the caller closed the input"
    );
}

#[test]
fn unit_a_started_answerer_closes_the_input_once_the_output_ends() {
    let closed = Arc::new(AtomicBool::new(false));
    let (replies, queue) = sync_channel(1);
    drop(replies);
    release_input_with(FlaggedInput(closed.clone()), queue, |work| {
        work();
        Ok(())
    });
    assert!(closed.load(Ordering::SeqCst));
}
