// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:00.751285
//+ Revised: 	2026/11/30 03:59:40.105258
// -----------------------------------------------------------------------------

//! The `orin-account` thread: it runs the requests (the sign-in's and the profile's) one at a time, so a slow one holds no slot of
//! the shared worker pool, and sends each answer to the window. It starts with the first request,
//! so a run without an account never starts it.

use crate::events::{Event, EventSender};
use orin_account::{AccountError, Answer, Job, Outcome, ProfileJob, SyncAnswer, SyncJob, Worker};
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    thread::{self, JoinHandle},
};

const THREAD: &str = "orin-account";
/// The generation that no request has: set at quit, so whatever runs is cancelled.
const NONE: u64 = u64::MAX;

/// What the window asks of the thread: a request of the sign-in, or of the profile, each with the
/// generation its answer is sent back with.
enum Request {
    SignIn(u64, Job),
    Profile(u64, ProfileJob),
    Sync(u64, SyncJob),
}

/// The thread, and what the window tells it.
pub struct AccountThread {
    jobs: mpsc::Sender<Request>,
    /// The generation the window still wants an answer for; any other is cancelled.
    wanted: Arc<AtomicU64>,
    /// A request is running now.
    busy: Arc<AtomicBool>,
    handle: JoinHandle<()>,
}

impl AccountThread {
    pub fn spawn(worker: Worker, sender: EventSender) -> io::Result<Self> {
        let (jobs, received) = mpsc::channel();
        let wanted = Arc::new(AtomicU64::new(NONE));
        let busy = Arc::new(AtomicBool::new(false));
        let (wants, running) = (wanted.clone(), busy.clone());
        let handle = thread::Builder::new()
            .name(THREAD.into())
            .spawn(move || serve(worker, &received, (&wants, &running), &sender))?;
        Ok(Self {
            jobs,
            wanted,
            busy,
            handle,
        })
    }

    /// Run `job` as request `generation`; false when the thread has ended.
    pub(super) fn send(&self, generation: u64, job: Job) -> bool {
        self.wanted.store(generation, Ordering::Release);
        self.jobs.send(Request::SignIn(generation, job)).is_ok()
    }

    /// Run the profile request `job`, after any request before it; its answer carries the
    /// profile's `generation`. False when the thread has ended.
    pub(super) fn send_profile(&self, generation: u64, job: ProfileJob) -> bool {
        self.jobs.send(Request::Profile(generation, job)).is_ok()
    }

    /// Run the preferences request `job`, after any request before it; its answer carries the
    /// sync's `generation`. False when the thread has ended.
    pub(super) fn send_sync(&self, generation: u64, job: SyncJob) -> bool {
        self.jobs.send(Request::Sync(generation, job)).is_ok()
    }

    /// No answer is wanted any more: a running sign-in is undone rather than kept.
    pub(super) fn cancel(&self) {
        self.wanted.store(NONE, Ordering::Release);
    }

    /// Stop at quit, never waiting for the network: an idle thread ends at once and is joined; one
    /// in a request is cancelled and left to end with Orin. A preferences change not sent yet
    /// (`last`) is sent first and waited for, which the quit bounds by its own limit.
    pub fn stop(self, last: Option<SyncJob>) {
        self.cancel();
        if let Some(job) = last {
            tracing::info!(target: "orin::account", "Sending the last preferences change before quitting");
            if self.jobs.send(Request::Sync(NONE, job)).is_ok() {
                drop(self.jobs);
                if self.handle.join().is_err() {
                    tracing::error!(target: "orin::account", "The account thread panicked");
                }
                return;
            }
        }
        drop(self.jobs);
        if self.busy.load(Ordering::Acquire) {
            tracing::info!(target: "orin::account", "Quitting during an account request; it ends with Orin");
            return;
        }
        if self.handle.join().is_err() {
            tracing::error!(target: "orin::account", "The account thread panicked");
        }
    }
}

/// Run each job as it comes, until the window lets go of the thread.
fn serve(
    mut worker: Worker,
    jobs: &mpsc::Receiver<Request>,
    (wanted, busy): (&AtomicU64, &AtomicBool),
    sender: &EventSender,
) {
    for request in jobs {
        busy.store(true, Ordering::Release);
        let answered = run(&mut worker, request, wanted);
        busy.store(false, Ordering::Release);
        if sender.send(answered).is_err() {
            tracing::debug!(target: "orin::account", "The window closed before an account request finished");
            return;
        }
    }
}

/// Run `request`; a panic in it is logged and answered as a failure.
fn run(worker: &mut Worker, request: Request, wanted: &AtomicU64) -> Event {
    match request {
        Request::SignIn(generation, job) => {
            let cancelled = || wanted.load(Ordering::Acquire) != generation;
            let outcome = orin_process::outcome("account request", || worker.run(job, &cancelled))
                .unwrap_or_else(|_| Outcome::from(Answer::Failed(AccountError::Unreadable)));
            Event::OrinAccount {
                generation,
                outcome,
            }
        }
        Request::Sync(generation, job) => {
            let answer = orin_process::outcome("preferences request", || worker.run_sync(job))
                .unwrap_or(SyncAnswer::Failed(AccountError::Unreadable));
            Event::OrinSync { generation, answer }
        }
        Request::Profile(generation, job) => {
            let call = job.call();
            let outcome = orin_process::outcome("profile request", || worker.run_profile(job))
                .unwrap_or(orin_account::ProfileOutcome {
                    call,
                    answer: orin_account::ProfileAnswer::Failed(AccountError::Unreadable),
                    cache: orin_account::profile::CacheState::Fine,
                });
            Event::OrinProfile {
                generation,
                outcome,
            }
        }
    }
}
