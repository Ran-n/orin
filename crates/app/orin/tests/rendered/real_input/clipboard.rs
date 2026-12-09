// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:43.650083
//+ Revised: 	2026/11/29 03:04:29.358028
// -----------------------------------------------------------------------------

//! The clipboard as a test found it: every format held in plain memory, which text, pictures and
//! files all have.

use anyhow::{Context, Result};
use windows::Win32::{
    Foundation::{GlobalFree, HANDLE, HGLOBAL},
    System::{
        DataExchange::{
            CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData, OpenClipboard,
            SetClipboardData,
        },
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock},
    },
};

/// Formats whose handle isn't memory: a bitmap, a metafile, a palette, an enhanced metafile and
/// what its owner draws. Windows makes the pictures among them again from the ones kept.
const NOT_MEMORY: [u32; 6] = [2, 3, 9, 14, 0x80, 0x82];
const ATTEMPTS: u32 = 20;

pub struct Clipboard(Vec<(u32, Vec<u8>)>);

/// The clipboard while this program has it open.
struct Open;

impl Open {
    fn new() -> Result<Self> {
        for _ in 1..ATTEMPTS {
            if unsafe { OpenClipboard(None) }.is_ok() {
                return Ok(Self);
            }
            // Another program has it for a moment.
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        unsafe { OpenClipboard(None) }.context("open the clipboard")?;
        Ok(Self)
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        if let Err(error) = unsafe { CloseClipboard() } {
            crate::rendered::note::note(&format!("the clipboard could not be closed: {error}"));
        }
    }
}

impl Clipboard {
    /// A clipboard holding `png` alone, in the "PNG" format screenshot tools and browsers use.
    #[cfg(feature = "agent-fixture")]
    pub fn png(png: Vec<u8>) -> Self {
        let format = unsafe {
            windows::Win32::System::DataExchange::RegisterClipboardFormatW(windows::core::w!("PNG"))
        };
        Self(vec![(format, png)])
    }

    pub fn read() -> Result<Self> {
        let _open = Open::new()?;
        let mut kept = Vec::new();
        let mut format = unsafe { EnumClipboardFormats(0) };
        while format != 0 {
            if !NOT_MEMORY.contains(&format)
                && let Some(bytes) = memory(format)
            {
                kept.push((format, bytes));
            }
            format = unsafe { EnumClipboardFormats(format) };
        }
        Ok(Self(kept))
    }

    /// Make the clipboard hold this again.
    pub fn write(&self) -> Result<()> {
        let _open = Open::new()?;
        unsafe { EmptyClipboard() }.context("empty the clipboard")?;
        for (format, bytes) in &self.0 {
            let handle = allocate(bytes)?;
            let given = unsafe { SetClipboardData(*format, Some(HANDLE(handle.0))) };
            if let Err(error) = given {
                // Refused, the memory is still this program's.
                let _ = unsafe { GlobalFree(Some(handle)) };
                return Err(error).context("give the clipboard its contents back");
            }
        }
        Ok(())
    }
}

/// A copy of what the clipboard holds in `format`.
fn memory(format: u32) -> Option<Vec<u8>> {
    let handle = unsafe { GetClipboardData(format) }.ok()?;
    let memory = HGLOBAL(handle.0);
    let size = unsafe { GlobalSize(memory) };
    let start = unsafe { GlobalLock(memory) };
    if start.is_null() {
        return None;
    }
    // SAFETY: the memory is locked, and `size` bytes long.
    let bytes = unsafe { std::slice::from_raw_parts(start.cast::<u8>(), size) }.to_vec();
    let _ = unsafe { GlobalUnlock(memory) };
    Some(bytes)
}

/// Memory holding `bytes`, as the clipboard takes it.
fn allocate(bytes: &[u8]) -> Result<HGLOBAL> {
    let memory = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) }.context("memory")?;
    let start = unsafe { GlobalLock(memory) };
    if start.is_null() {
        let _ = unsafe { GlobalFree(Some(memory)) };
        anyhow::bail!("memory for the clipboard could not be locked");
    }
    // SAFETY: the memory is locked, at least as long as `bytes`, and nobody else's.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), start.cast(), bytes.len()) };
    let _ = unsafe { GlobalUnlock(memory) };
    Ok(memory)
}
