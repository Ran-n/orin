// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:40.769429
//+ Revised: 	2026/11/26 07:06:48.581582
// -----------------------------------------------------------------------------

//! What the window does with each request from the test driver.

use super::{Request, reply};
use crate::workspace::Workspace;
use gpui::{Context, Keystroke, Window, px, size};
use serde_json::json;
use std::ops::RangeInclusive;

/// Requests handled per tick, so a flood can't hold up drawing.
const REQUESTS_PER_TICK: usize = 16;
/// The window sizes a test may ask for: those the app itself allows.
const WIDTHS: RangeInclusive<f32> = 1000.0..=7680.0;
const HEIGHTS: RangeInclusive<f32> = 680.0..=4320.0;

fn done(id: u64) {
    reply(json!({"id": id, "ok": true}));
}

fn refuse(id: u64, error: &str) {
    reply(json!({"id": id, "ok": false, "error": error}));
}

impl Workspace {
    pub fn poll_driver(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(driver) = &self.driver else {
            return;
        };
        let requests: Vec<Request> = driver.receiver.try_iter().take(REQUESTS_PER_TICK).collect();
        if requests.len() == REQUESTS_PER_TICK {
            // More may be waiting: look again at once rather than when the window next wakes.
            orin_process::wake::signal();
        }
        for request in requests {
            self.run_driver_command(&request, window, cx);
        }
    }

    fn run_driver_command(
        &mut self,
        request: &Request,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = request.id;
        match request.command.as_str() {
            "state" => reply(json!({"id": id, "ok": true, "state": self.driver_state(window, cx)})),
            "resize" => Self::resize_for_driver(request, window),
            "key" => Self::press_for_driver(request, window, cx),
            "quit" => {
                done(id);
                self.quitting.discard_edits = true;
                self.begin_shutdown("quit from the test driver", window, cx);
            }
            _ => refuse(id, "Unknown driver command."),
        }
    }

    /// A shortcut through the keymap, as a key press would send it, without the real keyboard.
    /// It runs after this update, so its action can reach the workspace; the answer goes once it
    /// has, so a test that looks next sees what it did.
    fn press_for_driver(request: &Request, window: &mut Window, cx: &mut Context<Self>) {
        let parsed = request.keys.as_deref().map(Keystroke::parse);
        match parsed {
            Some(Ok(keystroke)) => {
                let id = request.id;
                window.defer(cx, move |window, cx| {
                    window.dispatch_keystroke(keystroke, cx);
                    done(id);
                });
            }
            _ => refuse(request.id, "Invalid keystroke."),
        }
    }

    fn resize_for_driver(request: &Request, window: &mut Window) {
        match (request.width, request.height) {
            (Some(width), Some(height)) if WIDTHS.contains(&width) && HEIGHTS.contains(&height) => {
                window.resize(size(px(width), px(height)));
                done(request.id);
            }
            _ => refuse(request.id, "Invalid window size."),
        }
    }
}
