// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:44.111784
//+ Revised: 	2026/11/24 13:11:27.055014
// -----------------------------------------------------------------------------

//! The monitor the app is tested on: one at 100%, which is how the baselines were recorded, even
//! when the primary monitor is scaled.

use super::window::AppWindow;
use anyhow::{Context, Result, ensure};
use std::{
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{LPARAM, RECT},
        Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR},
        UI::{
            HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI},
            WindowsAndMessaging::{
                SPI_SETWORKAREA, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_NOSIZE,
                SWP_NOZORDER, SetWindowPos, WM_SETTINGCHANGE,
            },
        },
    },
    core::BOOL,
};

/// Dots per inch at 100%.
const UNSCALED: u32 = 96;
/// How long the app gets to answer each step of the move.
const MOVE_LIMIT: Duration = Duration::from_secs(10);
/// How far inside the monitor the window goes.
const INSET: i32 = 40;

/// Move the hidden window to a monitor at 100%. It stays where it is when there is none.
pub fn move_to_unscaled(window: &AppWindow) -> Result<()> {
    if scale_of(window) == UNSCALED || settled(window)? == UNSCALED {
        return Ok(());
    }
    let widest = unscaled_monitors()
        .into_iter()
        .max_by_key(|area| area.right - area.left);
    match widest {
        Some(area) => move_into(window, area),
        None => Ok(()),
    }
}

/// A monitor at 100% that `window` isn't on and fits in, when there is one.
pub fn another_unscaled(window: &AppWindow) -> Result<Option<RECT>> {
    let bounds = window.outside()?;
    let fits = |area: &RECT| {
        let here = (area.left..area.right).contains(&(bounds.left + INSET))
            && (area.top..area.bottom).contains(&(bounds.top + INSET));
        let width = bounds.right - bounds.left + 2 * INSET;
        let height = bounds.bottom - bounds.top + 2 * INSET;
        !here && area.right - area.left > width && area.bottom - area.top > height
    };
    Ok(unscaled_monitors().into_iter().find(fits))
}

/// Move `window` into `area`, a monitor at 100%.
pub fn move_into(window: &AppWindow, area: RECT) -> Result<()> {
    let (x, y) = (area.left + INSET, area.top + INSET);
    let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
    unsafe { SetWindowPos(window.handle, None, x, y, 0, 0, flags) }
        .context("move the window to a monitor at 100%")?;
    let deadline = Instant::now() + MOVE_LIMIT;
    while scale_of(window) != UNSCALED || window.outside()?.left != x {
        ensure!(
            Instant::now() < deadline,
            "the window did not reach the monitor at 100%"
        );
        thread::sleep(Duration::from_millis(20));
    }
    // GPUI still counts the first monitor's border into every size; it counts it again when
    // Windows says a setting changed.
    window.ask(WM_SETTINGCHANGE, SPI_SETWORKAREA.0 as usize, MOVE_LIMIT)?;
    Ok(())
}

/// The scale `window` is at once it has stopped moving: Orin puts it back where it was left.
fn settled(window: &AppWindow) -> Result<u32> {
    let deadline = Instant::now() + MOVE_LIMIT;
    let mut before = window.outside()?;
    loop {
        thread::sleep(Duration::from_millis(300));
        let now = window.outside()?;
        if now == before || Instant::now() > deadline {
            return Ok(scale_of(window));
        }
        before = now;
    }
}

fn scale_of(window: &AppWindow) -> u32 {
    unsafe { GetDpiForWindow(window.handle) }
}

fn unscaled_monitors() -> Vec<RECT> {
    let mut found: Vec<RECT> = Vec::new();
    let list = LPARAM(&raw mut found as isize);
    // What it returns only says whether the callback asked to stop, which it never does.
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(collect_unscaled), list) };
    found
}

unsafe extern "system" fn collect_unscaled(
    monitor: HMONITOR,
    _: HDC,
    area: *mut RECT,
    list: LPARAM,
) -> BOOL {
    let (mut x, mut y) = (0, 0);
    let read = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) };
    if read.is_ok() && x == UNSCALED {
        // EnumDisplayMonitors invokes this callback while the list and the area are alive.
        let list = unsafe { &mut *(list.0 as *mut Vec<RECT>) };
        list.push(unsafe { *area });
    }
    BOOL(1)
}
