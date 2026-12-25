/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/25 16:36:26.113828
+ Revised: 	2026/12/25 02:15:24.339224
*/

//! Being told to end by a signal on Linux and macOS: at log-out, from a closed terminal, or by
//! another program. The window hears of it as of any other news, and stops and saves.
//!
//! The handler only writes a byte to a socket, which is safe whatever it interrupted; a thread
//! that reads it does the rest. The second signal of a kind ends Orin at once, as it would any
//! program.

use crate::wake;
use std::{
    io::{self, Read},
    mem,
    os::{fd::IntoRawFd, unix::net::UnixStream},
    ptr,
    sync::atomic::{AtomicBool, AtomicI32, Ordering},
    thread,
};

/// Asked to end, left by its terminal, and interrupted from it.
const SIGNALS: [libc::c_int; 3] = [libc::SIGTERM, libc::SIGHUP, libc::SIGINT];
const THREAD: &str = "orin-quit-signal";

/// What the handler writes to; never closed, since a signal may come at any time.
static NOTICE: AtomicI32 = AtomicI32::new(-1);
static RECEIVED: AtomicBool = AtomicBool::new(false);

/// Watch for the signals from now on. For the main thread, first of all: a thread starts with those
/// blocked that the one making it blocks.
pub fn watch() -> io::Result<()> {
    watch_with(|| {
        RECEIVED.store(true, Ordering::Release);
        wake::signal();
    })
}

/// Whether a signal has told Orin to end.
pub fn received() -> bool {
    RECEIVED.load(Ordering::Acquire)
}

/// Run `told` on a thread of its own each time a signal comes.
fn watch_with(told: impl Fn() + Send + 'static) -> io::Result<()> {
    unblock()?;
    // The standard library closes both ends in the programs Orin starts.
    let (heard, notice) = UnixStream::pair()?;
    // A handler must never wait; a full socket already holds a notice.
    notice.set_nonblocking(true)?;
    thread::Builder::new()
        .name(THREAD.into())
        .spawn(move || listen(heard, told))?;
    NOTICE.store(notice.into_raw_fd(), Ordering::Release);
    SIGNALS.into_iter().try_for_each(handle)
}

/// Let the signals through to this thread. A program starts with those blocked that the thread starting
/// it blocks, and macOS's worker threads block them all: an updated Orin, which the old one starts as
/// it quits, was never told of any.
fn unblock() -> io::Result<()> {
    // SAFETY: all zeros is a valid set, and `sigemptyset` makes it an empty one.
    let (mut ours, mut before): (libc::sigset_t, libc::sigset_t) =
        unsafe { (mem::zeroed(), mem::zeroed()) };
    // SAFETY: both sets outlive the calls, and the signals are real ones.
    let result = unsafe {
        libc::sigemptyset(&mut ours);
        for signal in SIGNALS {
            libc::sigaddset(&mut ours, signal);
        }
        libc::pthread_sigmask(libc::SIG_UNBLOCK, &ours, &mut before)
    };
    if result != 0 {
        return Err(io::Error::from_raw_os_error(result));
    }
    // SAFETY: only reads the set the call above filled.
    if unsafe { libc::sigismember(&before, libc::SIGTERM) } == 1 {
        tracing::info!(target: "orin::exit", "Orin was started with the signals to end blocked");
    }
    Ok(())
}

fn listen(mut heard: UnixStream, told: impl Fn()) {
    let mut notice = [0];
    loop {
        match heard.read_exact(&mut notice) {
            Ok(()) => {
                tracing::info!(target: "orin::exit", "A signal told Orin to end");
                told();
            }
            Err(error) => {
                return tracing::error!(target: "orin::exit", %error, "Signals to end are no longer heard");
            }
        }
    }
}

/// Have [`notify`] handle `signal` once; after that it has its usual effect again.
fn handle(signal: libc::c_int) -> io::Result<()> {
    // SAFETY: all zeros is a valid `sigaction`: the default action, no flags, an empty mask.
    let (mut before, mut action): (libc::sigaction, libc::sigaction) =
        unsafe { (mem::zeroed(), mem::zeroed()) };
    // SAFETY: only reads the current action, into a struct that outlives the call.
    checked(unsafe { libc::sigaction(signal, ptr::null(), &mut before) })?;
    if before.sa_sigaction == libc::SIG_IGN {
        // Started to outlive its terminal (`nohup`).
        return Ok(());
    }
    action.sa_sigaction = notify as *const () as libc::sighandler_t;
    action.sa_flags = libc::SA_RESTART | libc::SA_RESETHAND;
    // SAFETY: a handler of the plain kind (no `SA_SIGINFO`), async-signal-safe, and never unloaded.
    checked(unsafe { libc::sigaction(signal, &action, ptr::null_mut()) })
}

fn checked(result: libc::c_int) -> io::Result<()> {
    if result == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

extern "C" fn notify(_signal: libc::c_int) {
    let byte = 1_u8;
    // SAFETY: `write` is async-signal-safe, the byte outlives it and the descriptor is never
    // closed; `errno` belongs to this thread and is left as the interrupted code had it.
    unsafe {
        let errno = errno();
        let before = *errno;
        libc::write(
            NOTICE.load(Ordering::Acquire),
            (&raw const byte).cast(),
            size_of::<u8>(),
        );
        *errno = before;
    }
}

/// Where this thread's `errno` is.
fn errno() -> *mut libc::c_int {
    // SAFETY: returns an address, and is async-signal-safe.
    #[cfg(target_os = "macos")]
    unsafe {
        libc::__error()
    }
    // SAFETY: as above.
    #[cfg(not(target_os = "macos"))]
    unsafe {
        libc::__errno_location()
    }
}

#[cfg(test)]
mod tests {
    use super::watch_with;
    use std::{sync::mpsc, time::Duration};

    #[test]
    fn regression_a_signal_to_end_is_heard_instead_of_ending_the_program() {
        // At a Linux log-out Orin was ended by it, and its unsaved edits were lost.
        // Nor did an updated Orin on macOS hear it, started by a thread that blocks it.
        block(libc::SIGTERM);
        let (told, hears) = mpsc::channel();
        watch_with(move || told.send(()).expect("the test listens")).expect("watched");
        // SAFETY: the signal has the handler above.
        assert_eq!(unsafe { libc::raise(libc::SIGTERM) }, 0);
        let heard = hears.recv_timeout(Duration::from_secs(30));
        heard.expect("the signal was heard");
    }

    fn block(signal: libc::c_int) {
        // SAFETY: a set of this function's own, with a real signal in it.
        let result = unsafe {
            let mut set: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            libc::sigaddset(&mut set, signal);
            libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut())
        };
        assert_eq!(result, 0);
    }
}
