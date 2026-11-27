// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:35:20.421592
//+ Revised: 	2026/11/26 19:42:17.814526
// -----------------------------------------------------------------------------

//! Process ownership shared by the shell PTY and structured agent transports.

pub mod background;
pub mod cancel;
pub mod capture;
pub mod dll;
pub mod ended;
pub mod launch;
mod outcome;
pub mod own_thread;
#[cfg(any(target_os = "linux", test))]
mod proc_stat;
#[cfg(unix)]
pub mod quit_signal;
#[cfg(any(unix, test))]
mod stop_each;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;
pub mod wake;

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

pub use outcome::{Panicked, outcome};
#[cfg(unix)]
pub use unix::{ProcessTree, configure};
#[cfg(windows)]
pub use windows::{ProcessTree, configure};

/// How long `stop()` waits for a session's reader and control threads. A descendant that left
/// the process tree can keep a pipe open forever; quitting must not wait on it.
pub const WORKER_JOIN_LIMIT: std::time::Duration = std::time::Duration::from_secs(5);

/// How a bounded join ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joined {
    Finished,
    Panicked,
    /// Still running after the limit; the thread is left to end with the process.
    Abandoned,
}

/// Join `worker`, giving up after `limit` so a blocked read can't hang shutdown.
///
/// A short-lived joiner thread does the blocking `join` and reports back, so the caller sleeps
/// until the worker ends or the limit passes instead of checking on a timer.
pub fn join_within(worker: std::thread::JoinHandle<()>, limit: std::time::Duration) -> Joined {
    let name = worker.thread().name().unwrap_or("unnamed").to_owned();
    let (done, ended) = std::sync::mpsc::channel();
    let joiner = std::thread::Builder::new()
        .name(format!("join {name}"))
        .spawn(move || {
            // The caller stopped listening once the limit passed; nothing is left to tell.
            let _ = done.send(worker.join().is_ok());
        });
    if let Err(error) = joiner {
        tracing::error!(thread = %name, %error, "Could not wait for a worker; leaving it to exit with Orin");
        return Joined::Abandoned;
    }
    match ended.recv_timeout(limit) {
        Ok(true) => Joined::Finished,
        Ok(false) => Joined::Panicked,
        Err(_) => {
            tracing::warn!(thread = %name, "Worker still blocked after stop; leaving it to exit with Orin");
            Joined::Abandoned
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn unit_bounded_join_reports_finished_panicked_and_abandoned() {
        let finished = std::thread::spawn(|| {});
        assert_eq!(
            join_within(finished, Duration::from_secs(5)),
            Joined::Finished
        );
        let panicked = std::thread::spawn(|| panic!("worker failure under test"));
        assert_eq!(
            join_within(panicked, Duration::from_secs(5)),
            Joined::Panicked
        );
        let (_keep, wait) = std::sync::mpsc::channel::<()>();
        let blocked = std::thread::spawn(move || {
            let _ = wait.recv_timeout(Duration::from_secs(30));
        });
        let started = std::time::Instant::now();
        assert_eq!(
            join_within(blocked, Duration::from_millis(100)),
            Joined::Abandoned
        );
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn unit_bounded_join_returns_when_the_worker_ends_not_at_the_limit() {
        let worker = std::thread::spawn(|| std::thread::sleep(Duration::from_millis(100)));
        let started = std::time::Instant::now();
        assert_eq!(
            join_within(worker, Duration::from_secs(30)),
            Joined::Finished
        );
        assert!(started.elapsed() < Duration::from_secs(5));
    }
}
