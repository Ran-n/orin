// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:38:39.848243
//+ Revised: 	2026/11/24 11:25:44.498692
// -----------------------------------------------------------------------------

//! The app under test stays off the developer's screen while the tests drive it.
//!
//! The app cloaks its own window in a `--test-driver` run (`crates/ui/workspace/src/test_window.rs`), unless
//! `ORIN_SHOW_TEST_WINDOW=1` asks to watch. These checks read the window from outside, the way
//! the developer would notice it.

use anyhow::{Context, Result, ensure};
use windows::Win32::{
    Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
    UI::WindowsAndMessaging::GetForegroundWindow,
};

use super::{driver::AppDriver, pixels, window::AppWindow};

/// Asks the app to show its window, with [`SHOWN`].
pub const SHOW_WINDOW_ENV: &str = "ORIN_SHOW_TEST_WINDOW";
pub const SHOWN: &str = "1";

/// Whether this run asked to watch the window.
fn shown() -> bool {
    std::env::var_os(SHOW_WINDOW_ENV).is_some_and(|value| value == SHOWN)
}

/// Whether DWM keeps the window off the screen, the taskbar and Alt+Tab.
fn is_cloaked(window: &AppWindow) -> Result<bool> {
    let mut cloaked = 0u32;
    unsafe {
        DwmGetWindowAttribute(
            window.handle,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        )
    }
    .context("query whether the native window is cloaked")?;
    Ok(cloaked != 0)
}

/// The window is hidden unless asked for, never takes the keyboard, and still renders.
pub fn hidden_window_flow() -> Result<()> {
    let shown = shown();
    let mut app = AppDriver::start()?;
    ensure!(
        is_cloaked(&app.window)? != shown,
        "the window must be cloaked unless ORIN_SHOW_TEST_WINDOW=1"
    );
    ensure!(
        shown || unsafe { GetForegroundWindow() } != app.window.handle,
        "a hidden test window must not take the foreground"
    );
    app.click("open-settings")?;
    app.wait_for("settings page", |state| state["page"] == "settings")?;
    pixels::assert_real_pixels(&app.capture_settled()?)?;
    app.shutdown()
}
