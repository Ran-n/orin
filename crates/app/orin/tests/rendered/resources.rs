// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:01:43.943927
//+ Revised: 	2026/11/23 11:00:24.447788
// -----------------------------------------------------------------------------

//! Resource budgets of the release app (`docs/design-decisions.md`, row 8): idle CPU against an empty GPUI window, idle
//! private bytes, start-up time, opening a Rust file, the CPU and memory of one streaming agent, and the CPU of resizing
//! beside a long Markdown preview. Every reading is of
//! the app's own process, taken from Windows by [`sample`] and [`elapsed_since_start`], so the test
//! driver's work stays out of it. The limits and their sources are in `resources/budgets.rs`, and the
//! release-only guard in `resources/release.rs`.
//!
//! Doesn't own: starting or driving the app (`driver/`), or the empty-window baseline (`resources/baseline.rs`).

mod baseline;
mod budgets;
pub mod idle;
pub mod open_file;
mod release;
pub mod resizing;
pub mod startup;
#[cfg(feature = "agent-fixture")]
pub mod streaming;
#[cfg(test)]
mod tests;

use std::{
    io,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use windows_sys::Win32::{
    Foundation::{CloseHandle, FILETIME, HANDLE, WAIT_OBJECT_0},
    System::{
        ProcessStatus::{
            K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
        },
        Threading::{
            GetProcessTimes, OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_SYNCHRONIZE,
            PROCESS_VM_READ, WaitForSingleObject,
        },
    },
};

/// The CPU time and private bytes Windows reports for one process at one moment.
#[derive(Clone, Copy, Debug)]
pub struct ProcessUsage {
    /// Kernel and user CPU time, summed over every thread, since the process started.
    pub cpu: Duration,
    /// Private committed bytes (`PrivateUsage`): memory the process allocated for itself.
    pub private_bytes: u64,
}

/// FILETIME counts 100-nanosecond ticks from 1601-01-01; the Unix epoch is this many seconds later.
const WINDOWS_EPOCH_TO_UNIX: Duration = Duration::from_secs(11_644_473_600);
const TICKS_PER_SECOND: u64 = 10_000_000;
const NANOSECONDS_PER_TICK: u32 = 100;
const ZERO_FILETIME: FILETIME = FILETIME {
    dwLowDateTime: 0,
    dwHighDateTime: 0,
};

/// Reads the CPU time and private bytes of a running process.
///
/// Errors when the process no longer exists or Windows refuses its handle. It never returns zeros
/// for a process it could not read, so a dead app can't pass a budget as idle.
pub fn sample(pid: u32) -> Result<ProcessUsage> {
    let process = ProcessHandle::open(pid)?;
    let cpu = process.running_times(pid)?.cpu;
    let private_bytes = process.private_bytes()?;
    Ok(ProcessUsage { cpu, private_bytes })
}

/// How long the process has been running, from its creation time. Start-up is measured from there,
/// so the fixture's own setup, which runs before the process exists, is not counted.
///
/// Errors when the process can't be read, or when its creation time is after now (the clock moved).
pub fn elapsed_since_start(pid: u32) -> Result<Duration> {
    let created = ProcessHandle::open(pid)?.running_times(pid)?.created;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)? + WINDOWS_EPOCH_TO_UNIX;
    now.checked_sub(created)
        .context("the process's start time is after now: the system clock moved")
}

/// What Windows keeps for a process: when it was created (since 1601), and its CPU time so far.
struct ProcessTimes {
    created: Duration,
    cpu: Duration,
}

/// What the handle may do: read times and memory, and wait for the process to end.
const ACCESS: u32 = PROCESS_QUERY_INFORMATION | PROCESS_VM_READ | PROCESS_SYNCHRONIZE;

/// An open process handle, closed when dropped.
struct ProcessHandle {
    raw: HANDLE,
}

impl ProcessHandle {
    fn open(pid: u32) -> Result<Self> {
        // SAFETY: only integers are passed; the handle is checked before any use.
        let raw = unsafe { OpenProcess(ACCESS, 0, pid) };
        ensure!(
            !raw.is_null(),
            "could not open process {pid} ({}): it has exited, or Windows refused access",
            io::Error::last_os_error()
        );
        Ok(Self { raw })
    }

    /// The process's times, or an error once it has exited. Windows keeps an exited process
    /// readable while any program still holds a handle to it, so opening it proves nothing.
    fn running_times(&self, pid: u32) -> Result<ProcessTimes> {
        ensure!(!self.has_exited(), "process {pid} has exited");
        self.times()
    }

    /// A process handle is signalled once the process ends, so a zero-wait tells whether it has.
    fn has_exited(&self) -> bool {
        // SAFETY: the handle is open, with the SYNCHRONIZE access a wait needs.
        unsafe { WaitForSingleObject(self.raw, 0) == WAIT_OBJECT_0 }
    }

    fn times(&self) -> Result<ProcessTimes> {
        let (mut created, mut exited, mut kernel, mut user) =
            (ZERO_FILETIME, ZERO_FILETIME, ZERO_FILETIME, ZERO_FILETIME);
        // SAFETY: the handle is open, and every pointer is to a FILETIME this function owns.
        let read =
            unsafe { GetProcessTimes(self.raw, &mut created, &mut exited, &mut kernel, &mut user) };
        ensure!(
            read != 0,
            "GetProcessTimes failed: {}",
            io::Error::last_os_error()
        );
        Ok(ProcessTimes {
            created: filetime_duration(created),
            cpu: filetime_duration(kernel) + filetime_duration(user),
        })
    }

    fn private_bytes(&self) -> Result<u64> {
        let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
        let size = u32::try_from(size_of::<PROCESS_MEMORY_COUNTERS_EX>())?;
        counters.cb = size;
        // SAFETY: `counters` lives across the call and `cb` gives its size. Windows fills the older
        // PROCESS_MEMORY_COUNTERS prefix, and `PrivateUsage` when `cb` covers it.
        let read = unsafe {
            K32GetProcessMemoryInfo(
                self.raw,
                (&raw mut counters).cast::<PROCESS_MEMORY_COUNTERS>(),
                size,
            )
        };
        ensure!(
            read != 0,
            "K32GetProcessMemoryInfo failed: {}",
            io::Error::last_os_error()
        );
        Ok(counters.PrivateUsage as u64)
    }
}

impl Drop for ProcessHandle {
    fn drop(&mut self) {
        // SAFETY: the handle came from OpenProcess and is closed only here.
        let closed = unsafe { CloseHandle(self.raw) };
        if closed == 0 {
            tracing::warn!(error = %io::Error::last_os_error(), "a process handle did not close");
        }
    }
}

/// A FILETIME read as a duration since its zero point.
fn filetime_duration(time: FILETIME) -> Duration {
    let ticks = (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    Duration::new(
        ticks / TICKS_PER_SECOND,
        (ticks % TICKS_PER_SECOND) as u32 * NANOSECONDS_PER_TICK,
    )
}
