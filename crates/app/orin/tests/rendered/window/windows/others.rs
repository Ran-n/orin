/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:37.038931
+ Revised: 	2026/12/27 07:13:54.526701
*/

//! The app's other windows, such as a chat's: found by their title among the process's windows,
//! and resized as a drag of their border would, without the real mouse.

use super::{super::monitor, AppWindow, count_in_pixels};
use anyhow::{Result, bail};
use std::{
    thread,
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::{HWND, LPARAM},
    UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOZORDER, SetWindowPos,
    },
};
use windows::core::BOOL;

/// How long a window has to appear.
const APPEAR_LIMIT: Duration = Duration::from_secs(30);

struct TitleSearch {
    process: u32,
    title: Vec<u16>,
    handle: HWND,
}

unsafe extern "system" fn find_titled_window(handle: HWND, argument: LPARAM) -> BOOL {
    // EnumWindows invokes this callback synchronously while TitleSearch remains alive.
    let search = unsafe { &mut *(argument.0 as *mut TitleSearch) };
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(handle, Some(&mut process)) };
    if process != search.process || !unsafe { IsWindowVisible(handle) }.as_bool() {
        return BOOL(1);
    }
    let mut text = [0_u16; 512];
    let length = unsafe { GetWindowTextW(handle, &mut text) };
    if text[..length.max(0) as usize] == search.title[..] {
        search.handle = handle;
        return BOOL(0);
    }
    BOOL(1)
}

impl AppWindow {
    /// The window of `process` titled exactly `title`, once it is shown, moved where the main
    /// window is measured.
    pub fn wait_titled(process: u32, title: &str) -> Result<Self> {
        count_in_pixels();
        let deadline = Instant::now() + APPEAR_LIMIT;
        loop {
            let mut search = TitleSearch {
                process,
                title: title.encode_utf16().collect(),
                handle: HWND::default(),
            };
            // Early termination makes EnumWindows return an error; handle is authoritative.
            let _ = unsafe {
                EnumWindows(
                    Some(find_titled_window),
                    LPARAM(&mut search as *mut TitleSearch as isize),
                )
            };
            if !search.handle.0.is_null() {
                let window = Self {
                    live: Default::default(),
                    driver: None,
                    handle: search.handle,
                };
                monitor::move_to_unscaled(&window)?;
                return Ok(window);
            }
            if Instant::now() > deadline {
                bail!("Orin process {process} opened no window titled {title:?}");
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// Give the window a new outer size in physical pixels, where it is.
    pub fn resize_outer(&self, width: i32, height: i32) -> Result<()> {
        let flags = SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE;
        unsafe { SetWindowPos(self.handle, None, 0, 0, width, height, flags) }?;
        thread::sleep(Duration::from_millis(300));
        Ok(())
    }
}
