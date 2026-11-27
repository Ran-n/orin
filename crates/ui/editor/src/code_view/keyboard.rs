// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 23:43:28.293568
//+ Revised: 	2026/11/24 05:00:30.389129
// -----------------------------------------------------------------------------

//! The keyboard given to the view: its editor takes it, once its file has been read.
//!
//! Until then, and while a diff or a preview is shown in the editor's place, the view keeps it, so
//! that nothing else gets it meanwhile and the person can still take it elsewhere. Doesn't own:
//! when the view is given it (the window's keys).

use super::CodeView;
use crate::controls::scroll_for;
use gpui::{App, Context, FocusHandle, KeyDownEvent, Window};
use orin_settings::ViewerMode;

/// The key context of everything in the view.
pub const CODE_CONTEXT: &str = "CodeView";

impl CodeView {
    /// Give the view the keyboard, for its editor.
    pub fn take_keyboard(&self, window: &mut Window) {
        window.focus(&self.focus);
    }

    pub(crate) fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    /// The editor's keyboard, while the editor is drawn.
    fn editor_focus(&self, cx: &App) -> Option<FocusHandle> {
        let drawn = self.viewer_mode(cx) == ViewerMode::File && !self.previewing_markdown(cx);
        let editor = self.editor.as_ref().filter(|_| drawn)?;
        Some(editor.read(cx).focus.clone())
    }

    /// The scroll keys move the diff or the Markdown preview while the view has the keyboard and no
    /// editor is drawn; the editor takes its own keys.
    pub(crate) fn scroll_key(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editor_focus(cx).is_some() {
            return;
        }
        let Some(step) = scroll_for(&event.keystroke.key, event.keystroke.modifiers) else {
            return;
        };
        if self.previewing_markdown(cx) {
            self.preview_list.scroll(step);
        } else {
            self.diff.scroll(step);
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// Pass the keyboard on to the editor that is drawn now; called while drawing, after which it
    /// moves.
    pub(crate) fn hand_keyboard_to_editor(&self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.focus.is_focused(window) || self.editor_focus(cx).is_none() {
            return;
        }
        cx.defer_in(window, |view, window, cx| {
            if view.focus.is_focused(window)
                && let Some(editor) = view.editor_focus(cx)
            {
                window.focus(&editor);
            }
        });
    }
}
