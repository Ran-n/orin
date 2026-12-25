/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:08:19.446235
+ Revised: 	2026/12/25 02:16:09.214539
*/

//! The test driver's pointer on macOS: native mouse events handed to the window's own view, as the
//! system would, so the real pointer never moves. GPUI has no way in of its own for them.

use super::{
    Request,
    commands::{done, refuse},
};
use crate::workspace::Workspace;
use cocoa::{
    base::{id as Object, nil},
    foundation::{NSPoint, NSRect},
};
use core_graphics::{
    display::CGDisplay,
    event::{CGEvent, CGEventType, CGMouseButton, EventField, ScrollEventUnit},
    event_source::{CGEventSource, CGEventSourceStateID},
    geometry::CGPoint,
};
use foreign_types::ForeignType;
use gpui::{Context, Window};
use objc::{class, msg_send, sel, sel_impl};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

// The core-graphics crate lacks this one.
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSetLocation(event: *mut <CGEvent as ForeignType>::CType, at: CGPoint);
}

/// Lines a wheel notch scrolls, as on Windows.
const LINES_A_NOTCH: f32 = 3.0;

/// A request's pointer: where it is and what it does there.
#[derive(serde::Deserialize)]
pub struct Pointer {
    /// In the window's logical pixels.
    x: Option<f32>,
    y: Option<f32>,
    /// `left` or `right`: the button pressed or let go, or held while the pointer moves.
    button: Option<String>,
    /// Turns of the wheel; negative scrolls down.
    notches: Option<f32>,
}

/// What the pointer does, with AppKit's number for it (`NSEventType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    LeftDown = 1,
    LeftUp = 2,
    RightDown = 3,
    RightUp = 4,
    Moved = 5,
    LeftDragged = 6,
}

impl Act {
    fn of(request: &Request) -> Option<Self> {
        match (request.command.as_str(), request.pointer.button.as_deref()) {
            ("move", None) => Some(Self::Moved),
            ("move", Some("left")) => Some(Self::LeftDragged),
            ("down", Some("left")) => Some(Self::LeftDown),
            ("down", Some("right")) => Some(Self::RightDown),
            ("up", Some("left")) => Some(Self::LeftUp),
            ("up", Some("right")) => Some(Self::RightUp),
            _ => None,
        }
    }
}

impl Workspace {
    /// Hand `request`'s pointer event to the window it names, and answer once it was handled.
    pub(super) fn point_for_driver(
        &self,
        request: &Request,
        main: &Window,
        cx: &mut Context<Self>,
    ) {
        let id = request.id;
        let (Some(target), Some(x), Some(y)) = (
            self.window_for_driver(request, main),
            request.pointer.x,
            request.pointer.y,
        ) else {
            return refuse(id, "No such window, or no place in it.");
        };
        let (act, notches) = (Act::of(request), request.pointer.notches);
        cx.defer(move |cx| {
            let view = target.update(cx, |_, window, _| view_of(window));
            let Ok(Some(view)) = view else {
                return refuse(id, "The window is gone.");
            };
            // From a task of its own: the view's handler changes the app, which is free only then.
            cx.spawn(async move |_| {
                let at = (f64::from(x), f64::from(y));
                match (act, notches) {
                    (Some(Act::RightDown), _) => {
                        right(view as Object, CGEventType::RightMouseDown, at)
                    }
                    (Some(Act::RightUp), _) => right(view as Object, CGEventType::RightMouseUp, at),
                    (Some(act), _) => send(view as Object, act, at),
                    (None, Some(notches)) => scroll(view as Object, notches, at),
                    (None, None) => return refuse(id, "Unknown or incomplete input."),
                }
                done(id);
            })
            .detach();
        });
    }
}

/// The window's `NSView`, as a number.
fn view_of(window: &Window) -> Option<usize> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::AppKit(handle) => Some(handle.ns_view.as_ptr() as usize),
        _ => None,
    }
}

/// Put `window` over the other tests' windows, which open at the same place, without the keyboard: the
/// system leaves a window that is covered with the picture it had.
pub(super) fn uncover(window: &Window) {
    if let Some(view) = view_of(window) {
        // SAFETY: Orin's own view, on the main thread, and a message every `NSWindow` takes.
        unsafe {
            let window: Object = msg_send![view as Object, window];
            let _: () = msg_send![window, orderFrontRegardless];
        }
    }
}

fn send(view: Object, act: Act, (x, y): (f64, f64)) {
    // SAFETY: Orin's own view, on the main thread, and messages every `NSView` and `NSEvent` takes.
    unsafe {
        let window: Object = msg_send![view, window];
        let number: isize = msg_send![window, windowNumber];
        let bounds: NSRect = msg_send![view, bounds];
        // AppKit counts from the bottom.
        let at = NSPoint::new(x, bounds.size.height - y);
        let clicks: isize = if matches!(act, Act::Moved) { 0 } else { 1 };
        let event: Object = msg_send![class!(NSEvent),
            mouseEventWithType: act as usize
            location: at
            modifierFlags: 0usize
            timestamp: 0f64
            windowNumber: number
            context: nil
            eventNumber: 0isize
            clickCount: clicks
            pressure: 1f32];
        let _: () = match act {
            Act::LeftDown => msg_send![view, mouseDown: event],
            Act::LeftUp => msg_send![view, mouseUp: event],
            Act::Moved => msg_send![view, mouseMoved: event],
            Act::LeftDragged => msg_send![view, mouseDragged: event],
            Act::RightDown | Act::RightUp => return,
        };
    }
}

/// Press the right button or let it go. AppKit makes no mouse event of its own that says which button it
/// is for, and GPUI goes by that.
fn right(view: Object, kind: CGEventType, at: (f64, f64)) {
    let source = CGEventSource::new(CGEventSourceStateID::Private);
    let event = source.and_then(|source| {
        CGEvent::new_mouse_event(source, kind, on_screen(view, at), CGMouseButton::Right)
    });
    let Ok(event) = event else {
        return tracing::error!(target: "orin::driver", "a right press could not be made");
    };
    event.set_integer_value_field(EventField::MOUSE_EVENT_CLICK_STATE, 1);
    // SAFETY: a live Core Graphics event, and Orin's own view on the main thread.
    unsafe {
        let event: Object = msg_send![class!(NSEvent), eventWithCGEvent: event.as_ptr()];
        let _: () = match kind {
            CGEventType::RightMouseDown => msg_send![view, rightMouseDown: event],
            _ => msg_send![view, rightMouseUp: event],
        };
    }
}

/// Turn the wheel.
fn scroll(view: Object, notches: f32, at: (f64, f64)) {
    let source = CGEventSource::new(CGEventSourceStateID::Private);
    let lines = (notches * LINES_A_NOTCH).round() as i32;
    let event = source.and_then(|source| {
        CGEvent::new_scroll_event(source, ScrollEventUnit::LINE, 1, lines, 0, 0)
    });
    let Ok(event) = event else {
        return tracing::error!(target: "orin::driver", "a wheel event could not be made");
    };
    let at = on_screen(view, at);
    // SAFETY: a live Core Graphics event, and Orin's own view on the main thread.
    unsafe {
        CGEventSetLocation(event.as_ptr(), at);
        let event: Object = msg_send![class!(NSEvent), eventWithCGEvent: event.as_ptr()];
        let _: () = msg_send![view, scrollWheel: event];
    }
}

/// Where a Core Graphics event has to be for its `NSEvent`, which belongs to no window, to say it is at
/// `(x, y)` in the view: AppKit then gives its place on the screen, counted from the bottom.
fn on_screen(view: Object, (x, y): (f64, f64)) -> CGPoint {
    // SAFETY: Orin's own view, on the main thread.
    let bounds: NSRect = unsafe { msg_send![view, bounds] };
    let screen = CGDisplay::main().bounds().size.height;
    CGPoint::new(x, screen - (bounds.size.height - y))
}
