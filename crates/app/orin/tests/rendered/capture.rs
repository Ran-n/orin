/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:13:22.918300
+ Revised: 	2026/12/27 07:12:35.724380
*/

//! Captures the app's window, which nobody sees: cloaked on Windows, on a virtual display on Linux
//! and off the screen on macOS.
//! Comparing a capture with its baseline is `snapshots.rs`.

#[cfg(windows)]
mod print_window;

use std::{
    thread,
    time::{Duration, Instant},
};

use anyhow::{Result, bail, ensure};
use image::RgbImage;

use super::window::AppWindow;

impl AppWindow {
    /// The window as it is now, with whatever the pointer is over.
    pub fn capture(&self) -> Result<RgbImage> {
        self.refuse_if_live()?;
        let (width, height) = self.dimensions()?;
        ensure!(width > 0 && height > 0, "native client has no pixels");
        self.pixels((width, height))
    }

    #[cfg(windows)]
    fn pixels(&self, size: (u32, u32)) -> Result<RgbImage> {
        print_window::pixels(self.handle, size)
    }

    #[cfg(not(windows))]
    fn pixels(&self, _: (u32, u32)) -> Result<RgbImage> {
        #[cfg(target_os = "macos")]
        self.shown_as_it_is()?;
        self.native.pixels()
    }

    /// Wait until two captures match, after moving the pointer off every control so no hover
    /// highlight or tooltip from the last click ends up in the image.
    pub fn capture_settled(&self) -> Result<RgbImage> {
        self.refuse_if_live()?;
        self.park_pointer()?;
        // A tooltip already shown goes only when the window is next drawn.
        self.drawn_afresh()?;
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut previous = self.capture_when_sized(deadline)?;
        loop {
            thread::sleep(Duration::from_millis(250));
            let current = self.capture_when_sized(deadline)?;
            if current == previous {
                return Ok(current);
            }
            if Instant::now() >= deadline {
                bail!("native window did not settle for screenshot");
            }
            previous = current;
        }
    }

    fn refuse_if_live(&self) -> Result<()> {
        ensure!(
            !self.live.get(),
            "a live session's window is never captured: its text can name the tester"
        );
        Ok(())
    }

    /// A capture once the window has a client area: Windows can briefly report it as empty
    /// while the window is resized or shown, which is not settled yet rather than a failure.
    fn capture_when_sized(&self, deadline: Instant) -> Result<RgbImage> {
        loop {
            let (width, height) = self.dimensions()?;
            if width > 0 && height > 0 || Instant::now() >= deadline {
                return self.capture();
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::AppWindow;
    use windows::Win32::Foundation::HWND;

    #[test]
    fn unit_a_live_window_refuses_every_capture() {
        let window = AppWindow {
            handle: HWND::default(),
            live: true.into(),
            driver: None,
        };
        let refused = window.capture().unwrap_err().to_string();
        assert!(refused.contains("never captured"), "{refused}");
        let refused = window.capture_settled().unwrap_err().to_string();
        assert!(refused.contains("never captured"), "{refused}");
    }
}
