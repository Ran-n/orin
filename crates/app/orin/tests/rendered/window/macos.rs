/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:58:46.728015
+ Revised: 	2026/12/24 20:54:49.389568
*/

//! The window as the window server knows it. Orin opens the window of a test-driver run past the
//! edge of the screen (`crates/ui/workspace/src/window_opening.rs`), where it is still drawn and can
//! be captured.

use super::driven::{Button, Pointer};
use anyhow::{Context, Result, ensure};
use core_foundation::{
    array::CFArray,
    base::{CFType, TCFType},
    dictionary::CFDictionary,
    number::CFNumber,
    string::{CFString, CFStringRef},
};
use core_graphics::{
    display::{
        CGDisplay, kCGNullWindowID, kCGWindowImageBoundsIgnoreFraming,
        kCGWindowImageNominalResolution, kCGWindowListExcludeDesktopElements,
        kCGWindowListOptionAll, kCGWindowListOptionIncludingWindow,
    },
    geometry::{CGPoint, CGRect, CGSize},
    window::{kCGWindowLayer, kCGWindowName, kCGWindowNumber, kCGWindowOwnerPID},
};
use image::RgbImage;
use serde_json::{Value, json};
use std::{
    process::Command,
    thread,
    time::{Duration, Instant},
};

/// How long the window server gets to draw a window for the first time.
const FIRST_IMAGE: Duration = Duration::from_secs(10);

pub struct Native {
    window: u32,
    process: u32,
}

type Window = CFDictionary<CFString, CFType>;

/// The window of `process`, titled `title` when one is given.
pub fn find(process: u32, title: Option<&str>) -> Result<Option<Native>> {
    let options = kCGWindowListOptionAll | kCGWindowListExcludeDesktopElements;
    let windows = CGDisplay::window_list_info(options, Some(kCGNullWindowID))
        .context("the window server listed no window")?;
    // SAFETY: the list is an array of dictionaries keyed by strings, as documented.
    let windows: CFArray<Window> =
        unsafe { CFArray::wrap_under_get_rule(windows.as_concrete_TypeRef().cast()) };
    let found = windows.iter().find(|window| {
        // Ordinary windows are on layer 0; menus and the app's own helpers are on others.
        number(window, unsafe { kCGWindowOwnerPID }) == Some(process.into())
            && number(window, unsafe { kCGWindowLayer }) == Some(0)
            && title.is_none_or(|title| text(window).as_deref() == Some(title))
    });
    let window = found.and_then(|window| number(&window, unsafe { kCGWindowNumber }));
    let window = window.map(u32::try_from).transpose()?;
    Ok(window.map(|window| Native { window, process }))
}

fn value(window: &Window, key: CFStringRef) -> Option<CFType> {
    // SAFETY: one of the window list's constant keys.
    let key = unsafe { CFString::wrap_under_get_rule(key) };
    window.find(&key).map(|value| value.clone())
}

fn number(window: &Window, key: CFStringRef) -> Option<i64> {
    value(window, key)?.downcast::<CFNumber>()?.to_i64()
}

fn text(window: &Window) -> Option<String> {
    let name = value(window, unsafe { kCGWindowName })?;
    Some(name.downcast::<CFString>()?.to_string())
}

impl Native {
    /// macOS itself wakes it for every event.
    pub fn wake(&self) -> Result<()> {
        Ok(())
    }

    pub fn dimensions(&self) -> Result<(u32, u32)> {
        Ok(self.pixels()?.dimensions())
    }

    /// Pixels to a logical one: a capture is taken at 100% whatever the display's scale.
    pub fn scale(&self) -> Result<f64> {
        Ok(1.0)
    }

    /// The window's pixels; a window just opened has none until the window server has drawn it.
    pub fn pixels(&self) -> Result<RgbImage> {
        let deadline = Instant::now() + FIRST_IMAGE;
        loop {
            match self.pixels_now() {
                Err(_) if Instant::now() < deadline => thread::sleep(Duration::from_millis(100)),
                pixels => return pixels,
            }
        }
    }

    fn pixels_now(&self) -> Result<RgbImage> {
        // The null rectangle: just the window, wherever it is.
        let nowhere = CGPoint::new(f64::INFINITY, f64::INFINITY);
        let image = CGDisplay::screenshot(
            CGRect::new(&nowhere, &CGSize::new(0., 0.)),
            kCGWindowListOptionIncludingWindow,
            self.window,
            kCGWindowImageBoundsIgnoreFraming | kCGWindowImageNominalResolution,
        )
        .context("the window server gave no image: allow this program to record the screen")?;
        ensure!(
            image.bits_per_pixel() == 32,
            "{} bits a pixel, not 32",
            image.bits_per_pixel()
        );
        let (width, height) = (image.width(), image.height());
        let data = image.data();
        let rows = data.bytes().chunks(image.bytes_per_row()).take(height);
        let rgb = rows
            .flat_map(|row| row[..width * 4].chunks_exact(4))
            .flat_map(|pixel| [pixel[2], pixel[1], pixel[0]])
            .collect();
        RgbImage::from_raw(u32::try_from(width)?, u32::try_from(height)?, rgb)
            .context("a whole image")
    }

    /// Have the app hand its window the event (`crates/ui/workspace/src/driver/pointer.rs`), so the
    /// real pointer stays where it is.
    pub fn pointer(
        &self,
        act: Pointer,
        (x, y): (f64, f64),
        ask: impl FnOnce(Value) -> Result<()>,
    ) -> Result<()> {
        let name = |button| match button {
            Button::Left => "left",
            Button::Right => "right",
        };
        ask(match act {
            Pointer::Move => json!({"command": "move", "x": x, "y": y}),
            Pointer::Drag => json!({"command": "move", "x": x, "y": y, "button": "left"}),
            Pointer::Down(button) => {
                json!({"command": "down", "x": x, "y": y, "button": name(button)})
            }
            Pointer::Up(button) => json!({"command": "up", "x": x, "y": y, "button": name(button)}),
            Pointer::Wheel(notches) => {
                json!({"command": "wheel", "x": x, "y": y, "notches": notches})
            }
        })
    }

    /// Ask its process to end, as a session's end does.
    pub fn ask_to_end(&self) -> Result<()> {
        let id = self.process.to_string();
        let sent = Command::new("kill").args(["-TERM", &id]).status()?;
        ensure!(sent.success(), "process {id} could not be asked to end");
        Ok(())
    }
}
