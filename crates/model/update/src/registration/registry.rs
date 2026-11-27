// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 19:26:21.964353
//+ Revised: 	2026/11/18 18:40:20.054640
// -----------------------------------------------------------------------------

//! The Windows registry, as far as keeping an installation's registration in step needs it.

use std::io;
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND},
    System::Registry::*,
};

/// The most UTF-16 units a registry string value is read up to; far beyond any path or name.
const MAX_TEXT_UNITS: usize = 32_768;
const BYTES_PER_UNIT: usize = size_of::<u16>();

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn checked(result: u32) -> io::Result<()> {
    match result {
        0 => Ok(()),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

/// The string in the first `bytes` bytes of `buffer`, without the terminator the registry keeps.
fn decoded(buffer: &[u16], bytes: usize) -> String {
    let units = (bytes / BYTES_PER_UNIT).min(buffer.len());
    String::from_utf16_lossy(&buffer[..units])
        .trim_end_matches('\0')
        .to_owned()
}

/// An open key under `HKEY_CURRENT_USER`, closed when dropped.
pub struct Key(HKEY);

impl Key {
    /// `None` when the key doesn't exist.
    pub fn open(path: &str) -> io::Result<Option<Self>> {
        let path = wide(path);
        let mut key: HKEY = std::ptr::null_mut();
        // `path` is terminated and `key` is a valid place for the handle.
        let result = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                path.as_ptr(),
                0,
                KEY_QUERY_VALUE | KEY_SET_VALUE,
                &mut key,
            )
        };
        match result {
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(None),
            result => checked(result).map(|()| Some(Self(key))),
        }
    }

    /// A string value; `None` when it doesn't exist.
    pub fn text(&self, name: &str) -> io::Result<Option<String>> {
        let name = wide(name);
        let mut buffer = vec![0u16; MAX_TEXT_UNITS];
        let mut bytes = (buffer.len() * BYTES_PER_UNIT) as u32;
        let result = self.get_text(&name, &mut buffer, &mut bytes);
        if result == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        checked(result)?;
        Ok(Some(decoded(&buffer, bytes as usize)))
    }

    /// `RegGetValueW` for a string value: its text lands in `buffer`, its byte length in `bytes`.
    fn get_text(&self, name: &[u16], buffer: &mut [u16], bytes: &mut u32) -> u32 {
        // `name` is terminated and `bytes` is the size of `buffer`.
        unsafe {
            RegGetValueW(
                self.0,
                std::ptr::null(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr().cast(),
                bytes,
            )
        }
    }

    pub fn set_text(&self, name: &str, text: &str) -> io::Result<()> {
        let bytes: Vec<u8> = wide(text)
            .iter()
            .flat_map(|unit| unit.to_ne_bytes())
            .collect();
        self.set(name, REG_SZ, &bytes)
    }

    pub fn set_number(&self, name: &str, number: u32) -> io::Result<()> {
        self.set(name, REG_DWORD, &number.to_ne_bytes())
    }

    /// Store `data`, laid out as the registry keeps a value of `kind`, under `name`.
    fn set(&self, name: &str, kind: u32, data: &[u8]) -> io::Result<()> {
        let name = wide(name);
        let length = data.len() as u32;
        // `name` is terminated and `data` points at `length` readable bytes.
        checked(unsafe { RegSetValueExW(self.0, name.as_ptr(), 0, kind, data.as_ptr(), length) })
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        // The handle came from `RegOpenKeyExW` and is closed once.
        unsafe { RegCloseKey(self.0) };
    }
}
