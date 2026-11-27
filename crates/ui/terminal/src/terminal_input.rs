// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:29:21.582171
//+ Revised: 	2026/11/25 19:51:08.440383
// -----------------------------------------------------------------------------

//! Native key and IME handling; committed text goes directly to the active PTY.

use super::terminal_view::TerminalView;
use gpui::{
    Bounds, Context, EntityInputHandler, KeyDownEvent, Keystroke, Modifiers, Pixels, Point,
    UTF16Selection, Window,
};
use orin_terminal::keyboard;
use std::ops::Range;

/// Which way Shift+Page Up / Page Down scrolls the history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HistoryPage {
    Up,
    Down,
}

impl HistoryPage {
    /// The page key's direction, when `key` is one.
    fn for_key(key: &str) -> Option<Self> {
        match key {
            "pageup" => Some(Self::Up),
            "pagedown" => Some(Self::Down),
            _ => None,
        }
    }

    /// The lines a page scrolls: positive back into the history.
    fn lines(self) -> i32 {
        match self {
            Self::Up => 12,
            Self::Down => -12,
        }
    }
}

/// Windows itself closes a window on Alt+F4 and opens its menu on Alt+Space.
fn belongs_to_the_system(key: &str, held: Modifiers) -> bool {
    cfg!(windows) && held.alt && !held.control && matches!(key, "f4" | "space")
}

/// Windows reports AltGr as Ctrl+Alt, and gpui only tells them apart on some keyboards: where the
/// two type a character of their own, such as @ or an accented letter, it is typed.
fn typed_with_altgr(keystroke: &Keystroke) -> bool {
    let held = keystroke.modifiers;
    cfg!(windows) && held.control && held.alt && keystroke.key_char.is_some()
}

/// Option types a character of its own on macOS, as in any other program there.
fn types_characters_with_alt(key: &str) -> bool {
    cfg!(target_os = "macos") && (key == "space" || key.chars().count() == 1)
}

impl TerminalView {
    pub fn key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke.key;
        let modifiers = event.keystroke.modifiers;
        let clipboard = modifiers.platform || (modifiers.control && modifiers.shift);
        if clipboard && key == "c" {
            self.copy_screen_text(cx);
        } else if clipboard && key == "v" {
            self.paste_clipboard(cx);
        } else if let Some(page) = HistoryPage::for_key(key).filter(|_| modifiers.shift) {
            self.scroll_history(page);
        } else if let Some(bytes) = self.key_bytes(event) {
            self.send(&bytes, cx);
        } else {
            return;
        }
        cx.stop_propagation();
    }

    /// The bytes a key press sends to the shell, when it sends any.
    fn key_bytes(&self, event: &KeyDownEvent) -> Option<Vec<u8>> {
        let key = &event.keystroke.key;
        let held = event.keystroke.modifiers;
        if belongs_to_the_system(key, held) || typed_with_altgr(&event.keystroke) {
            return None;
        }
        let modifiers = keyboard::Modifiers {
            control: held.control,
            alt: held.alt && !types_characters_with_alt(key),
            shift: held.shift,
        };
        keyboard::encode(key, modifiers, self.snapshot.cursor_keys)
    }

    fn copy_screen_text(&self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(self.snapshot.text.clone()));
    }

    fn paste_clipboard(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.send(&keyboard::paste(&text, self.snapshot.paste), cx);
        }
    }

    /// Scroll the history a page up or down, unless the session is busy.
    fn scroll_history(&self, page: HistoryPage) {
        if let Ok(session) = self.session.try_lock()
            && let Err(error) = session.scroll(page.lines())
        {
            tracing::warn!(%error, "Terminal history failed");
        }
    }
}

impl EntityInputHandler for TerminalView {
    fn text_for_range(
        &mut self,
        _range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        *adjusted = Some(0..self.composition.encode_utf16().count());
        Some(self.composition.clone())
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let end = self.composition.encode_utf16().count();
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        (!self.composition.is_empty()).then(|| 0..self.composition.encode_utf16().count())
    }
    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.composition.clear();
        cx.notify();
    }
    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // What was composed is drawn, and sending redraws nothing until the shell answers.
        if !std::mem::take(&mut self.composition).is_empty() {
            cx.notify();
        }
        self.send(text.as_bytes(), cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.composition = text.to_owned();
        // It is drawn at the cursor, which the history doesn't show.
        self.show_live_screen();
        cx.notify();
    }
    /// Where the input method's window opens: at the cursor, where what is composed is drawn.
    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        pane: Bounds<Pixels>,
        window: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(self.cursor_cell(pane, window))
    }
    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(0)
    }
}

#[cfg(all(test, feature = "test-support"))]
mod component_tests;
#[cfg(test)]
mod tests;
