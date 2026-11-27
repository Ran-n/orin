// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:38:27.670149
//+ Revised: 	2026/11/17 12:38:27.670149
// -----------------------------------------------------------------------------

//! The mouse wheel, posted to the window like its other input, so the real pointer and the
//! user's scrolling are never touched.

use super::window::AppWindow;
use anyhow::Result;
use windows::Win32::{
    Foundation::{LPARAM, POINT, WPARAM},
    Graphics::Gdi::ClientToScreen,
    UI::{
        HiDpi::GetDpiForWindow,
        WindowsAndMessaging::{PostMessageW, WHEEL_DELTA, WM_MOUSEWHEEL},
    },
};

const MAX_NOTCHES: i32 = i16::MAX as i32 / WHEEL_DELTA as i32;

impl AppWindow {
    /// Turn the wheel `notches` times at logical `(x, y)`; negative scrolls down.
    pub fn wheel(&self, x: f64, y: f64, notches: i32) -> Result<()> {
        let scale = unsafe { GetDpiForWindow(self.handle) } as f64 / 96.0;
        let mut point = POINT {
            x: (x * scale).round() as i32,
            y: (y * scale).round() as i32,
        };
        // Unlike clicks, wheel messages carry screen coordinates.
        unsafe { ClientToScreen(self.handle, &mut point) }.ok()?;
        let position = ((point.y as u32 & 0xffff) << 16) | (point.x as u32 & 0xffff);
        // A message carries up to 273 notches (the delta is a signed 16-bit count of 120ths).
        let mut left = notches;
        while left != 0 {
            let batch = left.clamp(-MAX_NOTCHES, MAX_NOTCHES);
            left -= batch;
            let delta = (((batch * WHEEL_DELTA as i32) as u32 & 0xffff) << 16) as usize;
            let position = LPARAM(position as isize);
            unsafe { PostMessageW(Some(self.handle), WM_MOUSEWHEEL, WPARAM(delta), position) }?;
        }
        Ok(())
    }
}
