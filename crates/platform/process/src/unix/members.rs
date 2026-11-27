// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:56:52.785576
//+ Revised: 	2026/11/25 19:51:02.083836
// -----------------------------------------------------------------------------

//! Which processes run, and which of them are a session's, asked of the system itself rather than of `ps`, which some
//! installations lack and which lists every process of the machine as text.
//!
//! Doesn't own: stopping them (`unix.rs`).

use std::io;

#[cfg(target_os = "linux")]
pub(super) fn live_processes_in(session: libc::pid_t) -> io::Result<Vec<libc::pid_t>> {
    let mut members = Vec::new();
    for entry in std::fs::read_dir("/proc")? {
        let Some(process) = process_id(&entry?) else {
            continue;
        };
        if stat_of(process).is_some_and(|stat| stat.live && stat.session == session) {
            members.push(process);
        }
    }
    Ok(members)
}

/// Whether `process` still runs: not gone, and not waiting to be reaped.
#[cfg(target_os = "linux")]
pub(super) fn is_live(process: libc::pid_t) -> bool {
    stat_of(process).is_some_and(|stat| stat.live)
}

/// What `/proc` says about `process`; one that ended has no file there any more.
#[cfg(target_os = "linux")]
fn stat_of(process: libc::pid_t) -> Option<crate::proc_stat::Stat> {
    let stat = std::fs::read(format!("/proc/{process}/stat")).ok()?;
    crate::proc_stat::parse(&String::from_utf8_lossy(&stat))
}

/// The process an entry of `/proc` describes; other entries have names that aren't numbers.
#[cfg(target_os = "linux")]
fn process_id(entry: &std::fs::DirEntry) -> Option<libc::pid_t> {
    entry.file_name().to_str()?.parse().ok()
}

/// How many processes may start between asking how many there are and listing them.
#[cfg(target_os = "macos")]
const SPARE: usize = 64;

#[cfg(target_os = "macos")]
pub(super) fn live_processes_in(session: libc::pid_t) -> io::Result<Vec<libc::pid_t>> {
    Ok(all_processes()?
        .into_iter()
        // SAFETY: getsid only queries the process and takes no pointers.
        .filter(|process| unsafe { libc::getsid(*process) } == session)
        .filter(|process| is_live(*process))
        .collect())
}

#[cfg(target_os = "macos")]
fn all_processes() -> io::Result<Vec<libc::pid_t>> {
    // SAFETY: a null buffer of no size asks only how many processes there are.
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    let count = usize::try_from(count).map_err(|_| io::Error::last_os_error())?;
    let mut processes: Vec<libc::pid_t> = vec![0; count + SPARE];
    let bytes = std::mem::size_of_val(processes.as_slice());
    let bytes = libc::c_int::try_from(bytes).map_err(io::Error::other)?;
    // SAFETY: the buffer is writable and exactly `bytes` long.
    let listed = unsafe { libc::proc_listallpids(processes.as_mut_ptr().cast(), bytes) };
    let listed = usize::try_from(listed).map_err(|_| io::Error::last_os_error())?;
    if listed == 0 {
        return Err(io::Error::last_os_error());
    }
    processes.truncate(listed);
    Ok(processes)
}

/// Whether `process` still runs: not gone, and not waiting to be reaped.
#[cfg(target_os = "macos")]
pub(super) fn is_live(process: libc::pid_t) -> bool {
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::zeroed();
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;
    let buffer = info.as_mut_ptr().cast();
    // SAFETY: the buffer is writable and exactly `size` bytes long.
    let read = unsafe { libc::proc_pidinfo(process, libc::PROC_PIDTBSDINFO, 0, buffer, size) };
    if read == size {
        // SAFETY: the call filled the whole structure, which started zeroed.
        return unsafe { info.assume_init() }.pbi_status != libc::SZOMB;
    }
    // A process of another user (one started with `sudo`) runs but can't be described.
    io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}
