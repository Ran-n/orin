// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:40.219417
//+ Revised: 	2026/11/24 07:48:51.728947
// -----------------------------------------------------------------------------

//! What the Code column shows under its tab: the editor, a Markdown preview, or a diff.

use crate::{
    assets::Icon,
    code_view::{Answer, CodeView},
    theme,
    widgets::{empty_hint, empty_state},
};
use gpui::{AnyElement, Context, div, prelude::*, rgb};
use orin_settings::ViewerMode;

/// What the diff views hold once Git answers that the file has no changes of that kind.
pub const NO_CHANGES: &str = "No changes in this view.";
const LOADING: &str = "Loading…";
const NO_STAGED_CHANGES: &str = "This file has no staged changes.";
const NO_UNSTAGED_CHANGES: &str = "This file has no unstaged changes.";

impl CodeView {
    pub(super) fn code_content(&self, cx: &Context<Self>) -> AnyElement {
        if self.viewer_mode(cx) == ViewerMode::File {
            return self.file_content(cx);
        }
        match self.answer {
            Answer::Awaited => empty_hint(LOADING),
            Answer::NoChanges => self.no_changes_notice(cx),
            Answer::Arrived => self.diff_content(),
            Answer::Failed => self.failure_notice(),
        }
    }

    /// Why the file or its diff couldn't be read.
    fn failure_notice(&self) -> AnyElement {
        div()
            .p_3()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().muted))
            .whitespace_normal()
            .child(self.content.to_string())
            .into_any_element()
    }

    /// The note that this view has no changes: none staged, or none unstaged.
    fn no_changes_notice(&self, cx: &Context<Self>) -> AnyElement {
        let none = match self.viewer_mode(cx) {
            ViewerMode::Staged => NO_STAGED_CHANGES,
            _ => NO_UNSTAGED_CHANGES,
        };
        empty_state(Icon::Check, none)
    }

    fn diff_content(&self) -> AnyElement {
        self.diff
            .render("diff-content")
            .size_full()
            .py_2()
            .font_family(theme::code_font())
            .text_size(theme::scaled(theme::TEXT_SIZE))
            .into_any_element()
    }

    /// The file itself: its Markdown preview, its editor, or what stands in until it loads.
    fn file_content(&self, cx: &Context<Self>) -> AnyElement {
        if self.previewing_markdown(cx)
            && let (Some(editor), Some(path)) = (&self.editor, self.open_file(cx))
        {
            return self.markdown_preview(path, editor.read(cx).buffer().text(), cx);
        }
        match &self.editor {
            Some(editor) => div().size_full().child(editor.clone()).into_any_element(),
            None if self.answer == Answer::Failed => self.failure_notice(),
            None => empty_hint(LOADING),
        }
    }
}
