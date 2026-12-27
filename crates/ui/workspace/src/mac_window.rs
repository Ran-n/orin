/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 11:13:45.815575
+ Revised: 	2026/12/27 11:13:45.815575
*/

//! What Orin's windows answer AppKit on macOS in place of GPUI's window class.
//!
//! GPUI 0.2.2 asks a window for its screen to learn the scale it draws at, and takes 200% for one that
//! is on none, as every window is until it is shown. On a screen at 100% nothing corrects that later:
//! the page was drawn at half its size in a corner of the window. So a window not shown yet answers
//! with the screen it is about to be shown on.

use cocoa::{
    base::{id, nil},
    foundation::{NSPoint, NSRect},
};
use objc::{
    class, msg_send,
    runtime::{Class, Imp, NO, Object, Sel, class_addMethod},
    sel, sel_impl,
};
use std::ffi::CStr;

/// `NSScreen *(id, SEL)`.
const SCREEN_TYPES: &CStr = c"@@:";

/// Have every window opened from now on know its screen before it is shown.
pub fn know_the_screen_from_the_start() -> Result<(), String> {
    let screen: extern "C" fn(&Object, Sel) -> id = screen;
    // SAFETY: it has the signature of the method it stands in for.
    let screen = unsafe { std::mem::transmute::<extern "C" fn(&Object, Sel) -> id, Imp>(screen) };
    answer(sel!(screen), screen, SCREEN_TYPES)
}

/// The screen the window is on; for one on none, the screen its middle is on, else the main one.
extern "C" fn screen(window: &Object, _: Sel) -> id {
    // SAFETY: AppKit's own methods, on the main thread, where windows are asked.
    unsafe {
        let shown_on: id = msg_send![super(window, class!(NSWindow)), screen];
        if shown_on != nil {
            return shown_on;
        }
        let frame: NSRect = msg_send![window, frame];
        let screens: id = msg_send![class!(NSScreen), screens];
        let count: usize = msg_send![screens, count];
        for index in 0..count {
            let screen: id = msg_send![screens, objectAtIndex: index];
            if holds(msg_send![screen, frame], middle(frame)) {
                return screen;
            }
        }
        msg_send![class!(NSScreen), mainScreen]
    }
}

fn middle(frame: NSRect) -> NSPoint {
    NSPoint::new(
        frame.origin.x + frame.size.width / 2.0,
        frame.origin.y + frame.size.height / 2.0,
    )
}

fn holds(area: NSRect, point: NSPoint) -> bool {
    let along = |from: f64, length: f64, at: f64| at >= from && at < from + length;
    along(area.origin.x, area.size.width, point.x)
        && along(area.origin.y, area.size.height, point.y)
}

/// Have GPUI's windows answer `method`, which they have from `NSWindow`, with `with`.
pub fn answer(method: Sel, with: Imp, types: &CStr) -> Result<(), String> {
    let class = Class::get("GPUIWindow").ok_or("GPUI has no window class")?;
    // SAFETY: a registered class, a function of the method's own signature, before any window.
    let added = unsafe {
        class_addMethod(
            (class as *const Class).cast_mut(),
            method,
            with,
            types.as_ptr(),
        )
    };
    if added == NO {
        return Err(format!("GPUI's window has its own {method:?}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{holds, middle};
    use cocoa::foundation::{NSPoint, NSRect, NSSize};

    fn area(x: f64, y: f64, width: f64, height: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
    }

    #[test]
    fn unit_a_window_opens_on_the_screen_that_holds_its_middle() {
        let left = area(0.0, 0.0, 1024.0, 768.0);
        let right = area(1024.0, -200.0, 1920.0, 1080.0);
        let window = area(900.0, 100.0, 800.0, 500.0);
        assert!(!holds(left, middle(window)), "only its edge is on this one");
        assert!(holds(right, middle(window)));
        assert!(
            !holds(left, NSPoint::new(1024.0, 10.0)),
            "the next screen's"
        );
        assert!(holds(right, NSPoint::new(1024.0, 10.0)));
    }
}
