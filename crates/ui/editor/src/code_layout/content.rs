/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:40.219417
+ Revised: 	2026/12/27 03:40:23.302485
*/

//! What the Code column shows under its tab: the editor, a Markdown preview, or a diff.

use crate::{
    assets::Icon,
    code_view::{Answer, CodeView},
    sentence::Sentence,
    texts, theme,
    widgets::{empty_hint, empty_state},
};
use gpui::{AnyElement, Context, div, prelude::*, rgb};
use orin_settings::ViewerMode;

impl CodeView {
    pub(super) fn code_content(&self, cx: &Context<Self>) -> AnyElement {
        if self.viewer_mode(cx) == ViewerMode::File {
            return self.file_content(cx);
        }
        match self.answer {
            Answer::Awaited => empty_hint(texts::loading()),
            Answer::NoChanges => self.no_changes_notice(cx),
            Answer::Arrived => self.diff_content(),
            Answer::Failed(why) => failure_notice(why),
        }
    }

    /// The note that this view has no changes: none staged, or none unstaged.
    fn no_changes_notice(&self, cx: &Context<Self>) -> AnyElement {
        let none = match self.viewer_mode(cx) {
            ViewerMode::Staged => texts::no_staged_changes(),
            _ => texts::no_unstaged_changes(),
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
        match (&self.editor, self.answer) {
            (Some(editor), _) => div().size_full().child(editor.clone()).into_any_element(),
            (None, Answer::Failed(why)) => failure_notice(why),
            (None, _) => empty_hint(texts::loading()),
        }
    }
}

/// Why the file or its diff couldn't be read.
fn failure_notice(why: Sentence) -> AnyElement {
    div()
        .p_3()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .whitespace_normal()
        .child(why.text())
        .into_any_element()
}
