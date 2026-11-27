// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:44.308486
//+ Revised: 	2026/11/26 15:30:42.810163
// -----------------------------------------------------------------------------

//! The real mouse and keyboard, for the few gestures only they can prove. Opt-in: it takes over the
//! machine's input, so it starts only when asked for, and puts everything back when it ends.
//!
//! Doesn't own: what a test does with it (`real_flow.rs`).

mod clipboard;
mod gestures;

use super::{
    driver::AppDriver,
    fixture::LaunchOptions,
    visibility::{SHOW_WINDOW_ENV, SHOWN},
    window::{AppWindow, count_in_pixels},
};
use anyhow::{Context, Result, bail, ensure};
use clipboard::Clipboard;
use gestures::{held, mouse, press, release};
use std::{
    env,
    ffi::OsStr,
    thread,
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::{HWND, POINT},
    Graphics::Gdi::ClientToScreen,
    UI::{
        HiDpi::GetDpiForWindow,
        Input::KeyboardAndMouse::{MOUSEEVENTF_LEFTUP, VK_CONTROL, VK_LBUTTON, VK_MENU, VK_SHIFT},
        WindowsAndMessaging::{
            GetCursorPos, GetForegroundWindow, GetShellWindow, SetCursorPos, SetForegroundWindow,
        },
    },
};

/// Set to `1` to let the tests that take over the mouse and keyboard run.
pub const REAL_INPUT_ENV: &str = "ORIN_REAL_INPUT";
/// How long the system and the app get to act on one step of a gesture.
const STEP: Duration = Duration::from_millis(40);
const FOREGROUND_LIMIT: Duration = Duration::from_secs(5);

/// Whether `value` asks for the real mouse and keyboard.
pub fn asked_for(value: Option<&OsStr>) -> bool {
    value.is_some_and(|value| value == "1")
}

/// The machine's input while a test has it; dropped, the cursor, the clipboard and the foreground
/// window are as they were, and no key or button is held.
pub struct RealInput {
    cursor: POINT,
    foreground: HWND,
    clipboard: Clipboard,
}

impl RealInput {
    /// Take the input over; `None`, and a note saying so, unless the run asked for it.
    pub fn take() -> Result<Option<Self>> {
        if !asked_for(env::var_os(REAL_INPUT_ENV).as_deref()) {
            say(&format!(
                "SKIPPED: set {REAL_INPUT_ENV}=1 to let it use the real mouse and keyboard"
            ));
            return Ok(None);
        }
        say("Taking over the mouse and keyboard until this test ends");
        // Read in the pixels it is put back in.
        count_in_pixels();
        let mut cursor = POINT::default();
        unsafe { GetCursorPos(&mut cursor) }.context("where the cursor is")?;
        Ok(Some(Self {
            cursor,
            foreground: unsafe { GetForegroundWindow() },
            clipboard: Clipboard::read()?,
        }))
    }

    /// Orin on the fixture project (when `project` says so), on the screen and in the foreground.
    pub fn start(&self, options: LaunchOptions) -> Result<AppDriver> {
        let mut options = options;
        options
            .env
            .push((SHOW_WINDOW_ENV.to_owned(), SHOWN.to_owned()));
        let app = AppDriver::start_with(options)?;
        self.bring_forward(&app.window)?;
        Ok(app)
    }

    pub fn bring_forward(&self, window: &AppWindow) -> Result<()> {
        let deadline = Instant::now() + FOREGROUND_LIMIT;
        while unsafe { GetForegroundWindow() } != window.handle {
            // Windows lets only the program that had the last input choose the foreground.
            press(VK_MENU)?;
            release(VK_MENU)?;
            let _ = unsafe { SetForegroundWindow(window.handle) };
            thread::sleep(STEP);
            if Instant::now() > deadline {
                bail!("Orin's window could not be brought to the foreground");
            }
        }
        // The Alt pressed above reaches Orin too; let it pass before a gesture starts.
        thread::sleep(STEP * 5);
        Ok(())
    }

    /// Put another window in the foreground: the desktop's.
    pub fn leave(&self, window: &AppWindow) -> Result<()> {
        let deadline = Instant::now() + FOREGROUND_LIMIT;
        while unsafe { GetForegroundWindow() } == window.handle {
            let _ = unsafe { SetForegroundWindow(GetShellWindow()) };
            thread::sleep(STEP);
            ensure!(Instant::now() < deadline, "Orin keeps the foreground");
        }
        Ok(())
    }
}

impl Drop for RealInput {
    fn drop(&mut self) {
        // As far as each goes: a test that failed is already reported.
        for key in [VK_CONTROL, VK_SHIFT, VK_MENU] {
            report("release a key", release(key));
        }
        if held(VK_LBUTTON) {
            report("release the button", mouse(MOUSEEVENTF_LEFTUP, 0));
        }
        report("put the clipboard back", self.clipboard.write());
        let moved = unsafe { SetCursorPos(self.cursor.x, self.cursor.y) };
        report("put the cursor back", moved.context("SetCursorPos"));
        let _ = unsafe { SetForegroundWindow(self.foreground) };
    }
}

fn report(what: &str, done: Result<()>) {
    if let Err(error) = done {
        crate::rendered::note::note(&format!("could not {what}: {error:#}"));
    }
}

/// Where the logical point `(x, y)` inside `window` is on the screen.
pub fn on_screen(window: &AppWindow, (x, y): (f64, f64)) -> Result<(i32, i32)> {
    let scale = f64::from(unsafe { GetDpiForWindow(window.handle) }) / 96.0;
    let mut point = POINT {
        x: (x * scale).round() as i32,
        y: (y * scale).round() as i32,
    };
    unsafe { ClientToScreen(window.handle, &mut point) }
        .ok()
        .context("a point on the screen")?;
    Ok((point.x, point.y))
}

pub fn in_foreground(window: &AppWindow) -> bool {
    unsafe { GetForegroundWindow() == window.handle }
}

/// Write past the test harness, which keeps what a passing test prints to itself: a skipped
/// test would otherwise read as a passed one.
fn say(note: &str) {
    crate::rendered::note::note(note);
}
