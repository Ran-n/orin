// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:47.028400
//+ Revised: 	2026/11/25 19:51:01.545144
// -----------------------------------------------------------------------------

//! Tool folders registered in the Windows environment, read from the registry so they are
//! found even when Orin was started with an older `PATH`.

use super::expand::expand_environment;
use std::{env, path::PathBuf};
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, WIN32_ERROR};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_NOEXPAND, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
    RegGetValueW,
};

/// Where the user's and the system's environment variables are kept.
const KEYS: [(HKEY, &str); 2] = [
    (HKEY_CURRENT_USER, "Environment"),
    (
        HKEY_LOCAL_MACHINE,
        "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment",
    ),
];
/// Variables that nvm for Windows points at its Node installation.
const NVM_VARIABLES: [&str; 2] = ["NVM_SYMLINK", "NVM_HOME"];
/// The longest value read, in UTF-16 units.
const MAX_VALUE_UNITS: usize = 32_768;

pub(super) fn tool_directories() -> Vec<PathBuf> {
    let expand = |text: &str| expand_environment(text, lookup);
    let mut directories = Vec::new();
    for (root, key) in KEYS {
        if let Some(path) = value(root, key, "Path") {
            directories.extend(env::split_paths(&expand(&path)));
        }
        for name in NVM_VARIABLES {
            if let Some(path) = value(root, key, name) {
                directories.push(PathBuf::from(expand(&path)));
            }
        }
    }
    directories
}

/// A variable as the registry holds it, else as this process inherited it.
fn lookup(name: &str) -> Option<String> {
    KEYS.iter()
        .find_map(|(root, key)| value(*root, key, name))
        .or_else(|| env::var(name).ok())
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// The space a registry string value is read into.
struct ValueBuffer {
    units: Vec<u16>,
    /// The buffer's size in bytes before the read, the value's length after it.
    bytes: u32,
}

impl ValueBuffer {
    fn new() -> Self {
        let units = vec![0u16; MAX_VALUE_UNITS];
        let bytes = (units.len() * 2) as u32;
        Self { units, bytes }
    }

    /// The text the read left in the buffer, without its terminator.
    fn text(&self) -> String {
        let units = (self.bytes as usize / 2).min(self.units.len());
        let text = String::from_utf16_lossy(&self.units[..units]);
        text.trim_end_matches('\0').to_owned()
    }
}

fn value(root: HKEY, key: &str, name: &str) -> Option<String> {
    let (key, name) = (wide(key), wide(name));
    let mut buffer = ValueBuffer::new();
    let result = read_value(root, &key, &name, &mut buffer);
    if result != 0 {
        // A value that isn't set is expected; anything else is worth knowing about.
        if ![ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND].contains(&result) {
            tracing::warn!(result, "Windows tool environment could not be read");
        }
        return None;
    }
    Some(buffer.text())
}

/// `RegGetValueW` for one string value: its text and byte length land in `buffer`.
fn read_value(root: HKEY, key: &[u16], name: &[u16], buffer: &mut ValueBuffer) -> WIN32_ERROR {
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND;
    let nowhere = std::ptr::null_mut();
    let data = buffer.units.as_mut_ptr().cast();
    let (key, name) = (key.as_ptr(), name.as_ptr());
    // The key/value strings are terminated and the output length describes this buffer.
    unsafe { RegGetValueW(root, key, name, flags, nowhere, data, &mut buffer.bytes) }
}
