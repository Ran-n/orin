// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 13:11:27.825645
//+ Revised: 	2026/11/25 19:51:11.063717
// -----------------------------------------------------------------------------

//! Puts the open window where it was remembered. GPUI places a window in the scale of the display
//! it was created on, which is the wrong spot on a display with another scale.

use super::{MIN_HEIGHT, MIN_WIDTH, fit};
use gpui::{App, Bounds, Pixels, Point, Size, Window, point, px, size};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MONITORINFO,
        MonitorFromPoint, MonitorFromWindow,
    },
    UI::{
        HiDpi::GetDpiForWindow,
        WindowsAndMessaging::{
            GetClientRect, GetWindowRect, IsZoomed, SW_MAXIMIZE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE,
            SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos, ShowWindow,
            USER_DEFAULT_SCREEN_DPI,
        },
    },
};

/// Moves without touching which window is on top or active.
const QUIET: u32 = SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER;

/// Where a window belongs.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// Its inside's corner, in the screen's own pixels.
    pub corner: (i32, i32),
    /// Its inside, in logical pixels.
    pub size: Size<Pixels>,
}

/// Put `window` at `spot`, unless no display shows that spot any more.
pub fn settle(window: &Window, spot: Spot, cx: &App) {
    let handle = HasWindowHandle::window_handle(window).map(|handle| handle.as_raw());
    let Ok(RawWindowHandle::Win32(handle)) = handle else {
        return tracing::warn!(target: "orin::desktop", "The window's place could not be restored");
    };
    let hwnd = handle.hwnd.get();
    // Once the window isn't borrowed: moving it sends it messages, answered before this returns.
    cx.spawn(async move |_| place(hwnd as HWND, spot)).detach();
}

fn place(hwnd: HWND, spot: Spot) {
    let Some(monitor) = monitor_of(hwnd, spot) else {
        return;
    };
    // SAFETY: Orin's own window, on its own thread; a window closed meanwhile is refused.
    let (maximized, here) = unsafe {
        let here = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        (IsZoomed(hwnd) != 0, here as isize)
    };
    if maximized && here == monitor {
        return;
    }
    if maximized {
        // SAFETY: as above.
        unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
    }
    // First the display, whose scale the size then counts in.
    move_to(hwnd, spot, Part::Corner);
    move_to(hwnd, spot, Part::All { monitor });
    if maximized {
        // SAFETY: as above.
        unsafe { ShowWindow(hwnd, SW_MAXIMIZE) };
    }
}

/// The display that shows the middle of `spot`, or its corner.
fn monitor_of(hwnd: HWND, spot: Spot) -> Option<isize> {
    let (x, y) = spot.corner;
    let (width, height) = device_size(hwnd, spot.size);
    let middle = POINT {
        x: x + width / 2,
        y: y + height / 2,
    };
    [middle, POINT { x, y }]
        .into_iter()
        // SAFETY: takes a point and returns a handle.
        .map(|point| unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONULL) } as isize)
        .find(|monitor| *monitor != 0)
}

/// `size` in the pixels of the display `hwnd` is on.
fn device_size(hwnd: HWND, size: Size<Pixels>) -> (i32, i32) {
    // SAFETY: reads a property of the window.
    let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / USER_DEFAULT_SCREEN_DPI as f32;
    let device = |length: Pixels| (f32::from(length) * scale).round() as i32;
    (device(size.width), device(size.height))
}

/// `spot` in the screen's own pixels, at the scale of the display `hwnd` is on.
fn device_bounds(hwnd: HWND, spot: Spot) -> Bounds<Pixels> {
    let (width, height) = device_size(hwnd, spot.size);
    let (x, y) = spot.corner;
    Bounds {
        origin: point(px(x as f32), px(y as f32)),
        size: size(px(width as f32), px(height as f32)),
    }
}

/// What of a spot is applied.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Corner,
    /// And the size, as far as the display it is on has room for it.
    All {
        monitor: isize,
    },
}

/// `inside`, in the screen's own pixels, as far as `monitor` has room for it: the size it had on a
/// larger display would leave its caption off this one.
fn fitted(hwnd: HWND, inside: Bounds<Pixels>, monitor: isize) -> Bounds<Pixels> {
    if fit::whole(inside, on_a_monitor) {
        return inside;
    }
    let Some(area) = area_of(monitor) else {
        return inside;
    };
    let least = device_size(hwnd, size(px(MIN_WIDTH), px(MIN_HEIGHT)));
    let least = size(px(least.0 as f32), px(least.1 as f32));
    fit::within(inside, area, least)
}

fn on_a_monitor(place: Point<Pixels>) -> bool {
    let place = POINT {
        x: f32::from(place.x) as i32,
        y: f32::from(place.y) as i32,
    };
    // SAFETY: takes a point and returns a handle.
    let monitor = unsafe { MonitorFromPoint(place, MONITOR_DEFAULTTONULL) };
    !monitor.is_null()
}

/// The area of `monitor`, unless it has gone meanwhile.
fn area_of(monitor: isize) -> Option<Bounds<Pixels>> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: the struct outlives the call and says its own size.
    let known = unsafe { GetMonitorInfoW(monitor as _, &mut info) } != 0;
    let RECT {
        left,
        top,
        right,
        bottom,
    } = info.rcMonitor;
    let corner = |x: i32, y: i32| point(px(x as f32), px(y as f32));
    known.then(|| Bounds::from_corners(corner(left, top), corner(right, bottom)))
}

fn move_to(hwnd: HWND, spot: Spot, part: Part) {
    let (mut outside, mut inside) = (RECT::default(), RECT::default());
    // SAFETY: the rectangles outlive the calls.
    unsafe {
        GetWindowRect(hwnd, &mut outside);
        GetClientRect(hwnd, &mut inside);
    }
    let across = outside.right - outside.left - inside.right;
    let down = outside.bottom - outside.top - inside.bottom;
    let wanted = device_bounds(hwnd, spot);
    let (room, flags) = match part {
        Part::Corner => (wanted, QUIET | SWP_NOSIZE),
        Part::All { monitor } => (fitted(hwnd, wanted, monitor), QUIET),
    };
    let whole = |length: Pixels| f32::from(length) as i32;
    let (width, height) = (whole(room.size.width), whole(room.size.height));
    // As GPUI counts it: half the border on each side.
    let (x, y) = (
        whole(room.origin.x) - across / 2,
        whole(room.origin.y) - down / 2,
    );
    // SAFETY: Orin's own window.
    let moved = unsafe {
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            x,
            y,
            width + across,
            height + down,
            flags,
        )
    };
    if moved == 0 {
        let error = std::io::Error::last_os_error();
        tracing::warn!(target: "orin::desktop", %error, "The window's place could not be restored");
    }
}
