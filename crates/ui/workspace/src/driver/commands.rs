/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:40.769429
+ Revised: 	2026/12/24 21:53:26.423338
*/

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

pub(super) fn done(id: u64) {
    reply(json!({"id": id, "ok": true}));
}

pub(super) fn refuse(id: u64, error: &str) {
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
            "drawn" if request.window.is_some() => self.answer_once_chat_drawn(request, window, cx),
            "drawn" => Self::answer_once_drawn(id, window),
            "resize" if request.window.is_some() => self.resize_chat_for_driver(request, cx),
            "resize" => Self::resize_for_driver(request, window),
            "key" => Self::press_for_driver(request, window, cx),
            "type" => self.type_for_driver(request, window, cx),
            #[cfg(target_os = "macos")]
            "move" | "down" | "up" | "wheel" => self.point_for_driver(request, window, cx),
            #[cfg(target_os = "linux")]
            "pointer" => self.pointer_for_driver(request, window, cx),
            "close" => self.close_for_driver(request, window, cx),
            "attach" => self.attach_for_driver(request, cx),
            "pick" => Self::pick_for_driver(request, cx),
            "drop_picture" => self.drop_picture_for_driver(request, cx),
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

    /// Files dropped on the selected agent's message box, without a real drag: the system's drag
    /// and drop can't be posted to a window that isn't on screen. They are read in the
    /// background, so a test waits for their thumbnails to be drawn.
    fn attach_for_driver(&mut self, request: &Request, cx: &mut Context<Self>) {
        let list = self.agent_list.read(cx);
        let Some(view) = list
            .selected_session(cx)
            .map(|index| list.agents[index].view.clone())
        else {
            refuse(request.id, "No agent is selected.");
            return;
        };
        let paths = request.paths.clone();
        view.update(cx, |view, cx| view.attach_paths(paths, cx));
        done(request.id);
    }

    /// The next file or folder picker answers the request's one path without opening: the
    /// system's picker can't be drawn or answered in a window that isn't on screen.
    fn pick_for_driver(request: &Request, cx: &mut Context<Self>) {
        match request.paths.as_slice() {
            [path] => {
                crate::folders::answer_next_pick(path.clone(), cx);
                done(request.id);
            }
            _ => refuse(request.id, "Name one path for the picker."),
        }
    }

    /// A picture dropped on the account's avatar, without a real drag, as `attach` does.
    fn drop_picture_for_driver(&mut self, request: &Request, cx: &mut Context<Self>) {
        let Some(path) = request.paths.first().cloned() else {
            refuse(request.id, "Name the picture to drop.");
            return;
        };
        self.orin_account
            .update(cx, |account, cx| account.take_picture(path, cx));
        done(request.id);
    }

    /// Answer once the window has drawn itself as it is now: until then the state's controls are where
    /// the frame before had them. A frame's callbacks run before it is drawn, so the second one's do
    /// after the first was.
    fn answer_once_drawn(id: u64, window: &mut Window) {
        #[cfg(target_os = "macos")]
        super::pointer::uncover(window);
        window.refresh();
        window.on_next_frame(move |window, _| {
            window.refresh();
            window.on_next_frame(move |_, _| done(id));
        });
    }

    /// The same for the chat window it names.
    fn answer_once_chat_drawn(&self, request: &Request, main: &Window, cx: &mut Context<Self>) {
        let id = request.id;
        let Some(chat) = self.window_for_driver(request, main) else {
            return refuse(id, "No such window.");
        };
        cx.defer(move |cx| {
            let asked = chat.update(cx, |_, window, _| Self::answer_once_drawn(id, window));
            if asked.is_err() {
                refuse(id, "The window is gone.");
            }
        });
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
