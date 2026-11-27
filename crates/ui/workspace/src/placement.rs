// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 21:12:54.909149
//+ Revised: 	2026/11/25 19:51:09.841132
// -----------------------------------------------------------------------------

//! Where the window is, as the settings remember it: its size and place while neither maximized
//! nor minimized, and whether it was maximized.
//!
//! Doesn't own: putting the open window there where GPUI can't (`placement/windows.rs`).

mod fit;
#[cfg(test)]
mod tests;
#[cfg(windows)]
pub mod windows;

use gpui::{Bounds, Pixels, Size, Window, WindowBounds, point, px, size};
use orin_settings::WorkspaceSettings;

/// The smallest window the regions fit in at their minimum widths, and the largest size a saved
/// one is given.
pub const MIN_WIDTH: f32 = 1000.0;
pub const MIN_HEIGHT: f32 = 680.0;
const MAX_WIDTH: f32 = 7680.0;
const MAX_HEIGHT: f32 = 4320.0;

/// Whether the window is on screen or minimized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Shown,
    Minimized,
}

/// The window as it is now.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub bounds: WindowBounds,
    pub visibility: Visibility,
    /// Of the display it is on.
    pub scale: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    width: f32,
    height: f32,
    position: Option<(f32, f32)>,
    /// The scale `position` counts in; unknown when an older Orin saved it.
    scale: Option<f32>,
    maximized: bool,
}

impl Placement {
    pub fn of(settings: &WorkspaceSettings) -> Self {
        Self {
            width: settings.width,
            height: settings.height,
            position: settings.position,
            scale: settings.position_scale,
            maximized: settings.maximized,
        }
    }

    pub fn store(self, settings: &mut WorkspaceSettings) {
        settings.width = self.width;
        settings.height = self.height;
        settings.position = self.position;
        settings.position_scale = self.scale;
        settings.maximized = self.maximized;
    }

    /// The placement once the window is `shown`. GPUI calls a minimized window windowed,
    /// whatever it returns to, and a full-screen one says nothing of it either: both keep what
    /// was known.
    pub fn after(self, shown: Shown) -> Self {
        if shown.visibility == Visibility::Minimized {
            return self;
        }
        let maximized = match shown.bounds {
            WindowBounds::Windowed(_) => false,
            WindowBounds::Maximized(_) => true,
            WindowBounds::Fullscreen(_) => self.maximized,
        };
        let restored = shown.bounds.get_bounds();
        Self {
            width: restored.size.width.into(),
            height: restored.size.height.into(),
            position: Some((restored.origin.x.into(), restored.origin.y.into())),
            scale: Some(shown.scale),
            maximized,
        }
    }

    /// The size the window opens at: the remembered one, as far as it makes sense.
    pub fn opening_size(self) -> Size<Pixels> {
        let width = self.width.clamp(MIN_WIDTH, MAX_WIDTH);
        let height = self.height.clamp(MIN_HEIGHT, MAX_HEIGHT);
        size(px(width), px(height))
    }

    /// The remembered place in the screen's own pixels, when the scale it counts in is known.
    #[cfg(any(windows, test))]
    pub fn on_screen(self) -> Option<(i32, i32)> {
        let ((x, y), scale) = self.position.zip(self.scale)?;
        Some(((x * scale).round() as i32, (y * scale).round() as i32))
    }

    /// Where the window opens: the remembered place when a display still shows it, else
    /// `centred`, no larger than the display it is on; maximized if it was.
    pub fn opening(self, centred: Bounds<Pixels>, displays: &[Bounds<Pixels>]) -> WindowBounds {
        let origin = self
            .position
            .map(|(x, y)| point(px(x), px(y)))
            .filter(|origin| displays.iter().any(|display| display.contains(origin)));
        let remembered = Bounds {
            origin: origin.unwrap_or(centred.origin),
            size: self.opening_size(),
        };
        let bounds = fit::on_displays(remembered, displays);
        if self.maximized {
            WindowBounds::Maximized(bounds)
        } else {
            WindowBounds::Windowed(bounds)
        }
    }
}

/// Which of `displays` shows the middle of `window`.
pub fn display_of(window: Bounds<Pixels>, displays: &[Bounds<Pixels>]) -> Option<usize> {
    let middle = window.center();
    displays
        .iter()
        .position(|display| display.contains(&middle))
}

/// Whether the window is minimized, which GPUI doesn't say; only Windows changes a minimized
/// window's bounds.
#[cfg(windows)]
pub fn visibility(window: &Window) -> Visibility {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::UI::WindowsAndMessaging::IsIconic;
    let handle = HasWindowHandle::window_handle(window).map(|handle| handle.as_raw());
    let Ok(RawWindowHandle::Win32(handle)) = handle else {
        // Nothing to ask.
        return Visibility::Shown;
    };
    // SAFETY: the window's own handle, alive while the window is borrowed.
    if unsafe { IsIconic(handle.hwnd.get() as _) } == 0 {
        Visibility::Shown
    } else {
        Visibility::Minimized
    }
}

#[cfg(not(windows))]
pub fn visibility(_window: &Window) -> Visibility {
    Visibility::Shown
}
