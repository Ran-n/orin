// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:14:24.318668
//+ Revised: 	2026/11/26 10:09:44.889308
// -----------------------------------------------------------------------------

//! The thread that colours code, so the window never waits on a grammar.
//!
//! A language's grammar compiles on its first use, which takes a tenth to half a second, and a
//! long file takes a while to parse; done while painting, either froze the window. Editors and
//! Markdown code blocks hand their text here instead, draw it plain until the colours come back,
//! and the window redraws when [`take_ready`] says new colours arrived.

use std::sync::{
    OnceLock,
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc::{self, Sender},
};

type Job = Box<dyn FnOnce() + Send + 'static>;

const THREAD: &str = "orin-highlight";

static JOBS: OnceLock<Option<Sender<Job>>> = OnceLock::new();
static READY: AtomicBool = AtomicBool::new(false);
/// The jobs queued or running.
static PENDING: AtomicUsize = AtomicUsize::new(0);

/// The highlight thread's queue, started on first use; `None` when the thread couldn't start.
fn jobs() -> Option<&'static Sender<Job>> {
    JOBS.get_or_init(start_thread).as_ref()
}

/// Starts the highlight thread, which runs each queued job in turn, and returns its queue.
fn start_thread() -> Option<Sender<Job>> {
    let (sender, receiver) = mpsc::channel::<Job>();
    let started = std::thread::Builder::new()
        .name(THREAD.into())
        .spawn(move || {
            for job in receiver {
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).is_err() {
                    tracing::error!(target: "orin::syntax", "Highlighting panicked; the code stays plain");
                }
                PENDING.fetch_sub(1, Ordering::AcqRel);
            }
        });
    match started {
        Ok(_) => Some(sender),
        Err(error) => {
            tracing::error!(target: "orin::syntax", %error, "Highlight thread could not start; code stays plain");
            None
        }
    }
}

/// Run `job` on the highlight thread, after the jobs already queued. Returns false when the
/// thread isn't running, so the caller keeps its text plain.
pub fn run(job: impl FnOnce() + Send + 'static) -> bool {
    let Some(jobs) = jobs() else {
        return false;
    };
    PENDING.fetch_add(1, Ordering::AcqRel);
    if jobs.send(Box::new(job)).is_err() {
        PENDING.fetch_sub(1, Ordering::AcqRel);
        tracing::error!(target: "orin::syntax", "Highlight thread has stopped; code stays plain");
        return false;
    }
    true
}

/// Compile the grammars for `languages` (extensions or fence words) on the highlight thread, so
/// their first use draws in colour at once.
pub fn warm(languages: Vec<String>) {
    run(move || {
        let languages: Vec<&str> = languages.iter().map(String::as_str).collect();
        orin_syntax::warm(&languages);
    });
}

/// A job finished with new colours: wake the window so it redraws them.
pub fn finished() {
    READY.store(true, Ordering::Release);
    orin_process::wake::signal();
}

/// Whether new colours arrived since the last call; the window redraws when they did.
pub fn take_ready() -> bool {
    READY.swap(false, Ordering::AcqRel)
}

/// Whether every colour asked for has been worked out and the window woken for it. The frame
/// that paints them may still be on its way: a check that the colours are on screen waits for two
/// frames alike (the rendered tests' `capture_settled`). Counting the colours still unpainted would
/// wait for ever on an editor kept but not drawn, as a hidden review's is.
pub fn settled() -> bool {
    PENDING.load(Ordering::Acquire) == 0 && !READY.load(Ordering::Acquire)
}
