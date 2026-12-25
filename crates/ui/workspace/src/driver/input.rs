/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:55:37.939940
+ Revised: 	2026/12/24 15:52:02.060182
*/

//! What the test driver types into, resizes and closes: the main window or a chat's. The Windows tests
//! post native messages for most of it; elsewhere a window that isn't on screen gets none.
//!
//! Doesn't own: the pointer, which GPUI only takes from the system (`pointer.rs` on macOS, the tests'
//! own X server on Linux).

use super::{
    Request,
    commands::{done, refuse},
};
use crate::{chat_window::ChatWindow, workspace::Workspace};
use gpui::{AnyWindowHandle, Context, Keystroke, Modifiers, Window, WindowHandle, px, size};

impl Workspace {
    /// Type `request`'s text in the window it names; it is answered once the text has been taken, so
    /// a test that looks next sees what it did.
    pub(super) fn type_for_driver(
        &self,
        request: &Request,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let id = request.id;
        let (Some(target), Some(text)) = (
            self.window_for_driver(request, window),
            request.text.as_deref(),
        ) else {
            return refuse(id, "No such window, or no text.");
        };
        let keys: Vec<_> = text.chars().map(typed).collect();
        // Its handlers change the workspace, which this update still holds.
        cx.defer(move |cx| {
            let handled = target.update(cx, |_, window, cx| {
                for key in keys {
                    window.dispatch_keystroke(key, cx);
                }
            });
            answer(id, handled);
        });
    }

    /// Close a window as its close button would.
    pub(super) fn close_for_driver(
        &mut self,
        request: &Request,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(folder) = request.window.as_deref() else {
            done(request.id);
            return self.begin_shutdown("window closed", window, cx);
        };
        let chat = self.chat_window_at(folder);
        let id = request.id;
        cx.defer(move |cx| {
            let Some(chat) = chat else {
                return refuse(id, "No such window.");
            };
            let asked = chat.update(cx, |chat, window, cx| {
                if chat.should_close(cx) {
                    window.remove_window();
                }
            });
            answer(id, asked);
        });
    }

    /// Give a chat's window the size asked for.
    pub(super) fn resize_chat_for_driver(&self, request: &Request, cx: &mut Context<Self>) {
        let id = request.id;
        let folder = request.window.as_deref();
        let (Some(chat), Some(width), Some(height)) = (
            folder.and_then(|folder| self.chat_window_at(folder)),
            request.width,
            request.height,
        ) else {
            return refuse(id, "No such window, or no size.");
        };
        cx.defer(move |cx| {
            let to = size(px(width), px(height));
            let resized = chat.update(cx, |_, window, _| window.resize(to));
            answer(id, resized);
        });
    }

    /// Say where the window has the pointer: what the pointer did before it came there, the window has
    /// handled.
    #[cfg(target_os = "linux")]
    pub(super) fn pointer_for_driver(
        &self,
        request: &Request,
        main: &Window,
        cx: &mut Context<Self>,
    ) {
        let id = request.id;
        let Some(target) = self.window_for_driver(request, main) else {
            return refuse(id, "No such window.");
        };
        cx.defer(move |cx| {
            let at = target.update(cx, |_, window, _| window.mouse_position());
            match at {
                Ok(at) => {
                    let (x, y) = (f32::from(at.x), f32::from(at.y));
                    super::reply(serde_json::json!({"id": id, "ok": true, "x": x, "y": y}));
                }
                Err(_) => refuse(id, "The window is gone."),
            }
        });
    }

    pub(super) fn window_for_driver(
        &self,
        request: &Request,
        main: &Window,
    ) -> Option<AnyWindowHandle> {
        match request.window.as_deref() {
            None => Some(main.window_handle()),
            Some(folder) => self.chat_window_at(folder).map(Into::into),
        }
    }

    /// The window of the chat in `folder`, named as the driver's state names it.
    fn chat_window_at(&self, folder: &str) -> Option<WindowHandle<ChatWindow>> {
        let mut chats = self.chats.iter();
        chats
            .find(|(path, _)| super::state::slashed(path) == folder)
            .map(|(_, window)| window)
    }
}

/// `character` as its key types it, with no modifier: the character already says what they made.
fn typed(character: char) -> Keystroke {
    Keystroke {
        modifiers: Modifiers::default(),
        key: character.to_lowercase().collect(),
        key_char: Some(character.to_string()),
    }
}

pub(super) fn answer<T>(id: u64, handled: gpui::Result<T>) {
    match handled {
        Ok(_) => done(id),
        Err(error) => {
            tracing::warn!(target: "orin::driver", %error, "the window an input was for is gone");
            refuse(id, "The window is gone.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::typed;

    #[test]
    fn unit_a_character_is_typed_as_written_by_its_own_key() {
        for (character, key) in [('A', "a"), ('ñ', "ñ"), ('/', "/")] {
            let typed = typed(character);
            assert_eq!(typed.key, key);
            assert_eq!(typed.key_char, Some(character.to_string()));
        }
    }
}
