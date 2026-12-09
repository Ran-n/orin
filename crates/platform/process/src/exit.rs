/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 18:29:54.482551
+ Revised: 	2026/12/02 19:25:48.185793
*/

//! Letting the process end promptly on a busy machine.
//!
//! On Windows, ending a process has every one of its threads run once to finish. A graphics
//! driver's helper threads run at the lowest priority there is (on 2026-12-02 eight threads of
//! NVIDIA's `nvwgf2umx.dll` were at 1). Any other work, even at idle priority, keeps those threads
//! off the processor, and Windows only lifts a starved thread every few seconds. Under load Orin
//! went on running for 10–33 s after its window had closed and it had logged its exit.
//!
//! Doesn't own: when the process ends (`main` returns once its cleanup is done).

/// What lifting the process's threads did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lifted {
    /// Threads that were below normal priority and now run at normal.
    pub lifted: usize,
    /// Threads whose priority couldn't be read or changed; they keep theirs.
    pub refused: usize,
}

/// Raise every other thread of this process below normal priority to normal, so the end of the
/// process isn't held up behind other programs. Call it once the cleanup is done, just before the
/// process ends: the threads it lifts are about to be ended anyway.
#[cfg(windows)]
pub fn lift_starved_threads() -> std::io::Result<Lifted> {
    windows_threads::lift_all()
}

/// Elsewhere the kernel ends every thread of an exiting process at once.
#[cfg(not(windows))]
pub fn lift_starved_threads() -> std::io::Result<Lifted> {
    Ok(Lifted::default())
}

#[cfg(windows)]
mod windows_threads {
    use super::Lifted;
    use std::{io, mem};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First,
                Thread32Next,
            },
            Threading::{
                GetCurrentProcessId, GetCurrentThreadId, GetThreadPriority, OpenThread,
                SetThreadPriority, THREAD_PRIORITY_NORMAL, THREAD_QUERY_LIMITED_INFORMATION,
                THREAD_SET_LIMITED_INFORMATION,
            },
        },
    };

    /// What `GetThreadPriority` answers when it fails (`MAXLONG`); `windows-sys` doesn't name it.
    const THREAD_PRIORITY_ERROR_RETURN: i32 = i32::MAX;

    pub(super) fn lift_all() -> io::Result<Lifted> {
        let mut lifted = Lifted::default();
        for thread in other_threads()? {
            match lift(thread) {
                Ok(true) => lifted.lifted += 1,
                Ok(false) => {}
                Err(error) => {
                    tracing::debug!(target: "orin::exit", thread, %error, "a thread's priority was left as it was");
                    lifted.refused += 1;
                }
            }
        }
        Ok(lifted)
    }

    /// The ids of this process's threads but the calling one.
    fn other_threads() -> io::Result<Vec<u32>> {
        // SAFETY: a read-only snapshot of the system's threads, closed below.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let threads = owned_by_this_process(snapshot);
        // SAFETY: the snapshot opened above, closed once after its last use.
        if unsafe { CloseHandle(snapshot) } == 0 {
            tracing::error!(target: "orin::exit", error = %io::Error::last_os_error(), "failed to close a thread snapshot");
        }
        Ok(threads)
    }

    fn owned_by_this_process(snapshot: HANDLE) -> Vec<u32> {
        // SAFETY: both calls take no arguments.
        let (process, current) = unsafe { (GetCurrentProcessId(), GetCurrentThreadId()) };
        let mut entry = THREADENTRY32 {
            dwSize: mem::size_of::<THREADENTRY32>() as u32,
            ..THREADENTRY32::default()
        };
        let mut threads = Vec::new();
        // SAFETY: a live snapshot and an entry whose size field matches its type.
        let mut available = unsafe { Thread32First(snapshot, &mut entry) } != 0;
        while available {
            if entry.th32OwnerProcessID == process && entry.th32ThreadID != current {
                threads.push(entry.th32ThreadID);
            }
            // SAFETY: the same snapshot and entry, enumerated further.
            available = unsafe { Thread32Next(snapshot, &mut entry) } != 0;
        }
        threads
    }

    /// Raise `thread` to normal priority if it is below; `true` when it was. A thread that ended
    /// since the snapshot can't be opened, which reads as an error here.
    fn lift(thread: u32) -> io::Result<bool> {
        let access = THREAD_QUERY_LIMITED_INFORMATION | THREAD_SET_LIMITED_INFORMATION;
        // SAFETY: opens a handle of this process's own to one of its threads, closed below.
        let handle = unsafe { OpenThread(access, 0, thread) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let lifted = lift_handle(handle);
        // SAFETY: the handle opened above, closed once after its last use.
        if unsafe { CloseHandle(handle) } == 0 {
            tracing::error!(target: "orin::exit", error = %io::Error::last_os_error(), "failed to close a thread handle");
        }
        lifted
    }

    fn lift_handle(handle: HANDLE) -> io::Result<bool> {
        // SAFETY: a live thread handle opened with query access.
        let priority = unsafe { GetThreadPriority(handle) };
        if priority == THREAD_PRIORITY_ERROR_RETURN {
            return Err(io::Error::last_os_error());
        }
        if priority >= THREAD_PRIORITY_NORMAL {
            return Ok(false);
        }
        // SAFETY: a live thread handle opened with set access, and a defined priority level.
        if unsafe { SetThreadPriority(handle, THREAD_PRIORITY_NORMAL) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(true)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, GetThreadPriority, SetThreadPriority, THREAD_PRIORITY_IDLE,
        THREAD_PRIORITY_NORMAL,
    };

    fn own_priority() -> i32 {
        // SAFETY: the pseudo handle of the calling thread.
        unsafe { GetThreadPriority(GetCurrentThread()) }
    }

    #[test]
    fn regression_a_thread_at_idle_priority_is_lifted_to_normal_before_the_end() {
        // A graphics driver's idle-priority threads held Orin's exit for up to 33 s under load.
        let (ready, lowered) = mpsc::channel();
        let (go, check) = mpsc::channel::<()>();
        let worker = std::thread::spawn(move || {
            // SAFETY: the pseudo handle of the calling thread, and a defined priority level.
            assert_ne!(
                unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_IDLE) },
                0
            );
            ready.send(()).unwrap();
            check.recv().unwrap();
            own_priority()
        });
        // Another test lifting at the same moment may lift this thread first, so its priority is
        // read only once this test has lifted.
        lowered.recv().unwrap();
        lift_starved_threads().unwrap();
        go.send(()).unwrap();
        assert_eq!(worker.join().unwrap(), THREAD_PRIORITY_NORMAL);
    }

    #[test]
    fn unit_threads_at_normal_priority_or_above_are_left_alone() {
        let before = own_priority();
        lift_starved_threads().unwrap();
        assert_eq!(own_priority(), before, "the calling thread isn't touched");
    }
}
