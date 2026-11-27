// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 16:03:00.052876
//+ Revised: 	2026/11/26 16:03:00.052876
// -----------------------------------------------------------------------------

//! Work that must run: on a thread of its own when one can be started, else on the caller's,
//! where waiting for it beats losing it.

use std::{
    io,
    sync::{Arc, Mutex, PoisonError},
    thread,
};

/// Work handed to a thread.
pub type Work = Box<dyn FnOnce() + Send>;

/// Starts `work` on a thread named after the first argument.
pub type Spawn = fn(String, Work) -> io::Result<()>;

/// Where work given to [`run_on_own_thread`] runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ran {
    /// On the thread started for it.
    OwnThread,
    /// On the caller's thread, because no thread could be started.
    Here,
}

/// Starts `work` on a new thread named `name`.
pub fn spawn_thread(name: String, work: Work) -> io::Result<()> {
    thread::Builder::new().name(name).spawn(work).map(drop)
}

/// Run `work` on a new thread named `name`, or here when none can be started.
pub fn run_on_own_thread(name: &str, work: impl FnOnce() + Send + 'static) -> Ran {
    run_spawned(name, Box::new(work), spawn_thread)
}

/// [`run_on_own_thread`], with the thread started by `spawn`.
pub fn run_spawned(name: &str, work: Work, spawn: Spawn) -> Ran {
    // Shared, so the work is still here when the thread that would take it doesn't start.
    let slot = Arc::new(Mutex::new(Some(work)));
    let taken = slot.clone();
    let Err(error) = spawn(name.into(), Box::new(move || run_once(&taken))) else {
        return Ran::OwnThread;
    };
    tracing::error!(target: "orin::background", %error, thread = name, "no thread could be started; the work runs on this one");
    run_once(&slot);
    Ran::Here
}

/// Run the work in `slot`, unless somebody already took it.
pub fn run_once(slot: &Mutex<Option<Work>>) {
    let work = slot.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(work) = work {
        work();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    fn no_threads(_: String, _: Work) -> io::Result<()> {
        Err(io::Error::other("no threads left"))
    }

    #[test]
    fn regression_work_whose_thread_cant_start_runs_here() {
        // It was dropped unrun: a closed folder never said so, and the window stayed loading.
        let (done, ran) = mpsc::channel();
        let caller = thread::current().id();
        let work = Box::new(move || done.send(thread::current().id()).unwrap());
        assert_eq!(run_spawned("test", work, no_threads), Ran::Here);
        assert_eq!(ran.try_recv(), Ok(caller));
    }

    #[test]
    fn unit_work_runs_on_its_own_named_thread() {
        let (done, ran) = mpsc::channel();
        let work = move || {
            done.send(thread::current().name().map(str::to_owned))
                .unwrap()
        };
        assert_eq!(run_on_own_thread("orin-test-own", work), Ran::OwnThread);
        let name = ran.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(name.as_deref(), Some("orin-test-own"));
    }
}
