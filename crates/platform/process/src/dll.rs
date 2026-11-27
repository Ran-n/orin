// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:56:51.467363
//+ Revised: 	2026/11/25 19:51:00.875865
// -----------------------------------------------------------------------------

//! Where Windows looks for a library named without a path.
//!
//! By default `LoadLibrary("x.dll")` also searches the current folder and `PATH`, so a cloned
//! repository holding a `conpty.dll` (a name `portable-pty` tries first) would run as Orin. Doesn't
//! own: which libraries are loaded.

use std::io;

/// Search only Orin's own folder, the system folder and folders added on purpose, from now on and
/// for the whole process. Call it first thing in `main`, before any other thread starts.
#[cfg(windows)]
pub fn restrict_library_search() -> io::Result<()> {
    use windows_sys::Win32::System::LibraryLoader::{
        LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, SetDefaultDllDirectories,
    };
    // SAFETY: the call takes a flag and no pointers.
    if unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_DEFAULT_DIRS) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Other systems never load a library from the current folder by name.
#[cfg(not(windows))]
pub fn restrict_library_search() -> io::Result<()> {
    Ok(())
}
