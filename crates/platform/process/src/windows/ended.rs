// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:45.627000
//+ Revised: 	2026/11/25 19:51:02.197424
// -----------------------------------------------------------------------------

//! Waiting for a process on Windows, by its handle.
//!
//! Doesn't own: the contract (`ended.rs`).

use crate::ended::Waited;
use std::{io, time::Duration};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_INVALID_PARAMETER, HANDLE, WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT,
    },
    System::Threading::{INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
};

pub(crate) fn wait_for_end(id: u32, limit: Duration) -> io::Result<Waited> {
    // SAFETY: opens a handle of this process's own, not inherited, that can only be waited on.
    let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, id) };
    if process.is_null() {
        return unopened(io::Error::last_os_error());
    }
    let waited = wait(process, limit);
    // SAFETY: the handle opened above, closed once, after its last use.
    if unsafe { CloseHandle(process) } == 0 {
        tracing::error!(error = %io::Error::last_os_error(), "failed to close a waited-for process");
    }
    waited
}

/// What a process that could not be opened means: Windows calls an id nothing runs under an
/// invalid parameter.
fn unopened(error: io::Error) -> io::Result<Waited> {
    if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER.cast_signed()) {
        return Ok(Waited::Ended);
    }
    Err(error)
}

fn wait(process: HANDLE, limit: Duration) -> io::Result<Waited> {
    // `INFINITE` itself would wait for ever.
    let limit = u32::try_from(limit.as_millis()).unwrap_or(INFINITE);
    // SAFETY: a live handle opened for waiting.
    match unsafe { WaitForSingleObject(process, limit.min(INFINITE - 1)) } {
        WAIT_OBJECT_0 => Ok(Waited::Ended),
        WAIT_TIMEOUT => Ok(Waited::StillRunning),
        WAIT_FAILED => Err(io::Error::last_os_error()),
        other => Err(io::Error::other(format!(
            "waiting for a process answered {other}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::ERROR_ACCESS_DENIED;

    #[test]
    fn unit_only_an_unknown_id_counts_as_ended() {
        let of = |code: u32| unopened(io::Error::from_raw_os_error(code.cast_signed()));
        assert_eq!(of(ERROR_INVALID_PARAMETER).unwrap(), Waited::Ended);
        let denied = of(ERROR_ACCESS_DENIED).unwrap_err();
        assert_eq!(denied.kind(), io::ErrorKind::PermissionDenied);
    }
}
