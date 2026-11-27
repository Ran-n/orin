// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:57:15.987714
//+ Revised: 	2026/11/25 19:51:02.386001
// -----------------------------------------------------------------------------

//! A library in the current folder is not loaded by name once the search is restricted. Alone in
//! its binary, because the restriction and the current folder belong to the whole process.

use orin_process::dll::restrict_library_search;

#[cfg(windows)]
#[test]
fn regression_a_library_planted_in_the_current_folder_is_not_loaded() {
    // `portable-pty` loads `conpty.dll` by bare name, so a repository could bring its own.
    const PLANTED: &str = "orin-planted-library.dll";
    let folder = tempfile::tempdir().unwrap();
    let system = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap());
    let library = system.join("System32").join("version.dll");
    std::fs::copy(library, folder.path().join(PLANTED)).unwrap();
    let before = std::env::current_dir().unwrap();
    std::env::set_current_dir(folder.path()).unwrap();

    let found_at_first = loads(PLANTED);
    restrict_library_search().unwrap();
    let found_after = loads(PLANTED);

    std::env::set_current_dir(before).unwrap();
    assert!(
        found_at_first,
        "the copy loads, so the test proves something"
    );
    assert!(!found_after, "the current folder is still searched");
    assert!(loads("version.dll"), "system libraries still load by name");
}

#[cfg(windows)]
fn loads(name: &str) -> bool {
    use windows::{
        Win32::{Foundation::FreeLibrary, System::LibraryLoader::LoadLibraryW},
        core::HSTRING,
    };
    // SAFETY: the name is a live, terminated string.
    match unsafe { LoadLibraryW(&HSTRING::from(name)) } {
        // SAFETY: the handle was just returned, and is released once.
        Ok(library) => unsafe { FreeLibrary(library) }.is_ok(),
        Err(_) => false,
    }
}

#[cfg(not(windows))]
#[test]
fn unit_restricting_the_search_changes_nothing_here() {
    assert!(restrict_library_search().is_ok());
}
