// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 06:19:33.094068
//+ Revised: 	2026/11/26 06:19:33.094068
// -----------------------------------------------------------------------------

//! A failure to start, said where the person can see it. Orin has no console on Windows, so when
//! nothing reads its error output (it was started from a shortcut or Explorer), a message box
//! says it instead.

use std::io::{self, Write};

/// Write `message` to the error output, and on Windows show it too when nothing reads that.
pub fn report(message: &str) {
    if let Err(error) = writeln!(io::stderr(), "{message}") {
        tracing::debug!(target: "orin::startup", %error, "the error output could not be written");
    }
    #[cfg(windows)]
    if !error_output_is_read() {
        show(message);
    }
}

/// Whether the error output leads anywhere: a console, a file or a pipe.
#[cfg(windows)]
fn error_output_is_read() -> bool {
    use std::os::windows::io::AsRawHandle;
    !io::stderr().as_raw_handle().is_null()
}

#[cfg(windows)]
fn show(message: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    let wide = |text: &str| text.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (text, caption) = (wide(message), wide("Orin could not start"));
    // SAFETY: both strings are live, NUL-terminated UTF-16 buffers; no owner window.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            caption.as_ptr(),
            MB_OK | MB_ICONERROR,
        )
    };
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn regression_a_failure_is_shown_only_when_no_one_reads_the_error_output() {
        // Started from a shortcut, a bad option or a log that couldn't open ended Orin unseen;
        // a test or a script, which reads the output, must never get a box that waits.
        assert!(super::error_output_is_read());
    }
}
