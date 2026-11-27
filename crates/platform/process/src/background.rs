// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:17:17.757458
//+ Revised: 	2026/11/26 10:09:44.284650
// -----------------------------------------------------------------------------

//! A bounded worker pool for filesystem and process operations.

use crate::{Joined, WORKER_JOIN_LIMIT, cancel::Cancel, join_within, outcome};
use std::sync::{
    Arc, Mutex,
    mpsc::{self, Receiver, SyncSender},
};
use std::thread::{self, JoinHandle};
use std::time::Instant;

type Job = Box<dyn FnOnce() + Send + 'static>;

/// One pool thread: runs queued jobs until the queue closes, skipping them once the pool is closing.
fn spawn_worker(
    index: usize,
    receiver: Arc<Mutex<Receiver<Job>>>,
    closing: Cancel,
) -> std::io::Result<JoinHandle<()>> {
    thread::Builder::new()
        .name(format!("orin-io-{index}"))
        .spawn(move || closing.scope(|| run_jobs(&receiver, &closing)))
}

/// Runs queued jobs until the queue closes, a panicking job is logged and the thread carries on.
fn run_jobs(receiver: &Mutex<Receiver<Job>>, closing: &Cancel) {
    loop {
        let job = receiver
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .recv();
        let Ok(job) = job else { break };
        // Nothing is left to show a queued job's result once the workspace is closing.
        if closing.is_cancelled() {
            continue;
        }
        // A panic is logged there; a job somebody waits for wraps its own work in `outcome` too,
        // so it can answer.
        if outcome("queued job", job).is_err() {
            continue;
        }
    }
}

pub struct Workers {
    sender: Option<SyncSender<Job>>,
    handles: Vec<JoinHandle<()>>,
    /// Raised when the pool shuts down: jobs still queued are dropped instead of run, and a
    /// command a running job captures is stopped.
    closing: Cancel,
}

impl Workers {
    pub fn new(size: usize, capacity: usize) -> std::io::Result<Self> {
        assert!(size > 0 && capacity > 0);
        let (sender, receiver) = mpsc::sync_channel::<Job>(capacity);
        let receiver = Arc::new(Mutex::new(receiver));
        let mut pool = Self {
            sender: Some(sender),
            handles: Vec::new(),
            closing: Cancel::new(),
        };
        for index in 0..size {
            let handle = spawn_worker(index, receiver.clone(), pool.closing.clone())?;
            pool.handles.push(handle);
        }
        Ok(pool)
    }

    pub fn submit(&self, job: impl FnOnce() + Send + 'static) -> Result<(), &'static str> {
        self.sender
            .as_ref()
            .ok_or("The workspace is closing.")?
            .try_send(Box::new(job))
            .map_err(|_| "The workspace is busy. Try again in a moment.")
    }

    /// Stop taking jobs, drop the queued ones, and wait for the running ones, but only up to
    /// the shared worker limit: a job blocked on a dead network share must not keep Orin from
    /// quitting. A worker left behind ends with the process.
    pub fn shutdown(&mut self) {
        self.shutdown_by(Instant::now() + WORKER_JOIN_LIMIT);
    }

    /// [`Workers::shutdown`], waiting no later than `deadline`: a caller with several things to
    /// stop shares one deadline among them.
    pub fn shutdown_by(&mut self, deadline: Instant) {
        tracing::debug!(target: "orin::background", workers = self.handles.len(), "stopping background workers");
        self.closing.cancel();
        self.sender.take();
        for handle in self.handles.drain(..) {
            let left = deadline.saturating_duration_since(Instant::now());
            if join_within(handle, left) == Joined::Panicked {
                tracing::error!(target: "orin::background", "Could not join a background worker");
            }
        }
    }
}

impl Drop for Workers {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    /// Queue `count` jobs that each add one to the count returned, which they hold until they
    /// run or are dropped.
    fn queue_counted(workers: &Workers, count: usize) -> Arc<AtomicUsize> {
        let ran = Arc::new(AtomicUsize::new(0));
        for _ in 0..count {
            let ran = ran.clone();
            workers
                .submit(move || {
                    ran.fetch_add(1, Ordering::SeqCst);
                })
                .unwrap();
        }
        ran
    }

    #[test]
    fn regression_shutdown_drops_queued_jobs_and_does_not_wait_on_a_blocked_one() {
        // One worker held by a job that outlives the join limit, with more jobs queued behind
        // it: shutdown used to run them all and wait without a deadline.
        let mut workers = Workers::new(1, 4).unwrap();
        let (started, running) = mpsc::channel();
        let (release, held) = mpsc::channel::<()>();
        workers
            .submit(move || {
                started.send(()).unwrap();
                let _ = held.recv_timeout(Duration::from_secs(60));
            })
            .unwrap();
        running.recv_timeout(Duration::from_secs(10)).unwrap();
        let ran = queue_counted(&workers, 3);
        let begun = Instant::now();
        workers.shutdown();
        assert!(
            begun.elapsed() < crate::WORKER_JOIN_LIMIT + Duration::from_secs(5),
            "shutdown waited on the blocked job"
        );
        assert!(
            workers.submit(|| {}).is_err(),
            "a closed pool takes no jobs"
        );
        // Let the held job finish: the worker then meets the queued jobs and drops them. Each
        // holds `ran`, so they are all gone, run or dropped, once only this one is left.
        drop(release);
        let deadline = Instant::now() + Duration::from_secs(10);
        while Arc::strong_count(&ran) > 1 {
            assert!(
                Instant::now() < deadline,
                "the queued jobs were never let go"
            );
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            ran.load(Ordering::SeqCst),
            0,
            "queued jobs ran after shutdown"
        );
    }

    #[test]
    fn unit_a_shared_deadline_bounds_the_whole_shutdown() {
        let mut workers = Workers::new(2, 2).unwrap();
        let mut releases = Vec::new();
        for _ in 0..2 {
            let (release, held) = mpsc::channel::<()>();
            releases.push(release);
            workers
                .submit(move || {
                    let _ = held.recv_timeout(Duration::from_secs(10));
                })
                .unwrap();
        }
        let begun = Instant::now();
        workers.shutdown_by(begun + Duration::from_millis(200));
        assert!(begun.elapsed() < Duration::from_secs(2));
    }
}
