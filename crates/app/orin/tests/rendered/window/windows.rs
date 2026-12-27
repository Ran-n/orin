/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:13:22.766174
+ Revised: 	2026/12/27 07:12:35.861875
*/

//! The app's native window: finding it and posting mouse and keyboard messages to it. The real
//! pointer and keyboard are never used.

// The other windows are the chat windows, which only the fixture agent opens.
#[cfg(feature = "agent-fixture")]
#[path = "windows/others.rs"]
mod others;

use std::{
    rc::Rc,
    sync::Once,
    thread,
    time::{Duration, Instant},
};

use super::monitor;
use crate::rendered::driver::Pipe;
use anyhow::{Context, Result, bail};
use serde_json::json;
use windows::Win32::{
    Foundation::{HWND, LPARAM, RECT, WPARAM},
    UI::{
        HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
            SetProcessDpiAwarenessContext,
        },
        WindowsAndMessaging::*,
    },
};
use windows::core::BOOL;

pub struct AppWindow {
    pub handle: HWND,
    /// Set for a live session on the tester's own agent account, whose text can name them: no
    /// capture is taken, so none of it can reach a baseline or the README.
    pub(crate) live: std::cell::Cell<bool>,
    /// The app's driver, and the chat this window shows if it isn't the main one.
    pub(crate) driver: Option<(Rc<Pipe>, Option<String>)>,
}

struct Search {
    process: u32,
    handle: HWND,
}

unsafe extern "system" fn find_process_window(handle: HWND, argument: LPARAM) -> BOOL {
    // EnumWindows invokes this callback synchronously while Search remains alive.
    let search = unsafe { &mut *(argument.0 as *mut Search) };
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(handle, Some(&mut process)) };
    if process == search.process && unsafe { IsWindowVisible(handle) }.as_bool() {
        search.handle = handle;
        return BOOL(0);
    }
    BOOL(1)
}

/// Make this process count in each monitor's own pixels, as the app does.
pub fn count_in_pixels() {
    static DPI_AWARE: Once = Once::new();
    DPI_AWARE.call_once(|| {
        // Failure means a test process manifest already selected its DPI mode.
        let _ =
            unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    });
}

impl AppWindow {
    /// Windows itself wakes it for every message.
    pub fn wake(&self) -> Result<()> {
        Ok(())
    }

    /// Its input is posted to it; it asks `pipe` only to draw it, or the chat in `chat`, again.
    pub fn driven_by(mut self, pipe: Rc<Pipe>, chat: Option<String>) -> Self {
        self.driver = Some((pipe, chat));
        self
    }

    /// Wait until it has drawn itself again.
    pub fn drawn_afresh(&self) -> Result<()> {
        if let Some((pipe, chat)) = &self.driver {
            pipe.request(json!({"command": "drawn", "window": chat}))?;
        }
        Ok(())
    }

    pub fn wait(process: u32) -> Result<Self> {
        count_in_pixels();
        // Only a failing test waits this long: loading the program from a busy disk has taken over 30 s.
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let mut search = Search {
                process,
                handle: HWND::default(),
            };
            // Early termination makes EnumWindows return an error; handle is authoritative.
            let _ = unsafe {
                EnumWindows(
                    Some(find_process_window),
                    LPARAM(&mut search as *mut Search as isize),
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
                bail!("Orin process {process} did not open a native window");
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// Where the window is on the screen, its border included.
    pub fn outside(&self) -> Result<RECT> {
        let mut bounds = RECT::default();
        unsafe { GetWindowRect(self.handle, &mut bounds) }.context("where the window is")?;
        Ok(bounds)
    }

    pub fn dimensions(&self) -> Result<(u32, u32)> {
        let mut bounds = RECT::default();
        unsafe { GetClientRect(self.handle, &mut bounds) }.context("query native client bounds")?;
        Ok((
            (bounds.right - bounds.left) as u32,
            (bounds.bottom - bounds.top) as u32,
        ))
    }

    /// Move the pointer to the status bar's empty left corner, where nothing reacts to hover.
    pub fn park_pointer(&self) -> Result<()> {
        let (_, height) = self.dimensions()?;
        let scale = unsafe { GetDpiForWindow(self.handle) } as f64 / 96.0;
        let y = f64::from(height) / scale - 3.0;
        unsafe {
            PostMessageW(
                Some(self.handle),
                WM_MOUSEMOVE,
                WPARAM(0),
                self.coordinate(2.0, y),
            )?;
        }
        Ok(())
    }

    /// Logical coordinates to the device-pixel `LPARAM` mouse messages carry.
    pub fn coordinate(&self, x: f64, y: f64) -> LPARAM {
        let scale = unsafe { GetDpiForWindow(self.handle) } as f64 / 96.0;
        LPARAM((((y * scale).round() as u32) << 16 | (x * scale).round() as u32) as isize)
    }

    /// Press at `from`, move in steps with the left button held, and release at `to`.
    pub fn drag(&self, from: (f64, f64), to: (f64, f64)) -> Result<()> {
        const STEPS: u32 = 8;
        unsafe {
            PostMessageW(
                Some(self.handle),
                WM_MOUSEMOVE,
                WPARAM(0),
                self.coordinate(from.0, from.1),
            )?;
            PostMessageW(
                Some(self.handle),
                WM_LBUTTONDOWN,
                WPARAM(1),
                self.coordinate(from.0, from.1),
            )?;
            for step in 1..=STEPS {
                let progress = f64::from(step) / f64::from(STEPS);
                let x = from.0 + (to.0 - from.0) * progress;
                let y = from.1 + (to.1 - from.1) * progress;
                PostMessageW(
                    Some(self.handle),
                    WM_MOUSEMOVE,
                    WPARAM(1),
                    self.coordinate(x, y),
                )?;
            }
            PostMessageW(
                Some(self.handle),
                WM_LBUTTONUP,
                WPARAM(0),
                self.coordinate(to.0, to.1),
            )?;
        }
        Ok(())
    }

    pub fn click(&self, x: f64, y: f64) -> Result<()> {
        let coordinate = self.coordinate(x, y);
        unsafe {
            PostMessageW(Some(self.handle), WM_MOUSEMOVE, WPARAM(0), coordinate)?;
            PostMessageW(Some(self.handle), WM_LBUTTONDOWN, WPARAM(1), coordinate)?;
            PostMessageW(Some(self.handle), WM_LBUTTONUP, WPARAM(0), coordinate)?;
        }
        Ok(())
    }

    /// A right-click posted to the window, as `click` posts a left one.
    pub fn right_click(&self, x: f64, y: f64) -> Result<()> {
        let coordinate = self.coordinate(x, y);
        unsafe {
            PostMessageW(Some(self.handle), WM_MOUSEMOVE, WPARAM(0), coordinate)?;
            PostMessageW(Some(self.handle), WM_RBUTTONDOWN, WPARAM(2), coordinate)?;
            PostMessageW(Some(self.handle), WM_RBUTTONUP, WPARAM(0), coordinate)?;
        }
        Ok(())
    }

    pub fn type_text(&self, text: &str) -> Result<()> {
        for character in text.encode_utf16() {
            unsafe {
                PostMessageW(
                    Some(self.handle),
                    WM_CHAR,
                    WPARAM(character as usize),
                    LPARAM(1),
                )
            }?;
        }
        Ok(())
    }

    /// Enter, queued behind what `type_text` posted. A key sent through the driver instead
    /// (`AppDriver::press`) can overtake typed text the window hasn't read yet.
    pub fn enter(&self) -> Result<()> {
        self.key(0x0D, 0x1C)
    }

    /// Escape, queued behind what `type_text` posted, as `enter` is.
    #[cfg(feature = "agent-fixture")]
    pub fn escape(&self) -> Result<()> {
        self.key(0x01B, 0x01)
    }

    /// One press of the key with virtual-key code `key` and scan code `scan`.
    fn key(&self, key: usize, scan: isize) -> Result<()> {
        let down = 1 | (scan << 16);
        let up = down | 0xC000_0000u32 as isize;
        unsafe {
            PostMessageW(Some(self.handle), WM_KEYDOWN, WPARAM(key), LPARAM(down))?;
            PostMessageW(Some(self.handle), WM_KEYUP, WPARAM(key), LPARAM(up))?;
        }
        Ok(())
    }

    /// Send `message`, as Windows does, and wait for what the window answers.
    pub fn ask(&self, message: u32, wparam: usize, within: Duration) -> Result<usize> {
        let mut answer = 0;
        let limit = u32::try_from(within.as_millis()).context("the limit is in milliseconds")?;
        // SAFETY: `answer` outlives the call, which returns once answered or after `limit`.
        let sent = unsafe {
            SendMessageTimeoutW(
                self.handle,
                message,
                WPARAM(wparam),
                LPARAM(0),
                SMTO_NORMAL,
                limit,
                Some(&mut answer),
            )
        };
        if sent.0 == 0 {
            bail!("the window did not answer message {message:#x} within {within:?}");
        }
        Ok(answer)
    }

    pub fn close(&self) {
        let _ = unsafe { PostMessageW(Some(self.handle), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
}
