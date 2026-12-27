/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 13:04:29.328814
+ Revised: 	2026/12/27 04:09:32.657510
*/

//! The review's and documents' toggle buttons: the look and the tooltip each one shows. The
//! headers and the Markdown breadcrumb use them, so the two always name the same action the same way.

use crate::{
    assets::Icon, code_view::CodeView, controls::Emphasis, keymap, texts::regions as texts,
};
use gpui::App;

/// Whether the review spans the conversation's width too, or sits beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReviewWidth {
    Wide,
    Beside,
}

/// What a Markdown file's view shows: its rendered form or its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::layout) enum MarkdownShows {
    Preview,
    Source,
}

impl MarkdownShows {
    /// What `code`'s open file shows now.
    pub(in crate::layout) fn of(code: &CodeView, cx: &App) -> Self {
        if code.previewing_markdown(cx) {
            Self::Preview
        } else {
            Self::Source
        }
    }
}

/// The wide toggle's emphasis: lit while the review is wide.
pub(super) fn wide_emphasis(width: ReviewWidth) -> Emphasis {
    match width {
        ReviewWidth::Wide => Emphasis::Selected,
        ReviewWidth::Beside => Emphasis::Ghost,
    }
}

/// What the wide toggle says: what pressing it does to the review.
pub(super) fn wide_tooltip(width: ReviewWidth, cx: &App) -> String {
    match width {
        ReviewWidth::Wide => keymap::with_keys(texts::review_narrow(), "toggle_wide_review", cx),
        ReviewWidth::Beside => keymap::with_keys(texts::review_wide(), "toggle_wide_review", cx),
    }
}

/// The preview toggle's emphasis and glyph: lit with the source's icon while previewing.
pub(in crate::layout) fn preview_look(shows: MarkdownShows) -> (Emphasis, Icon) {
    match shows {
        MarkdownShows::Preview => (Emphasis::Selected, Icon::EditSource),
        MarkdownShows::Source => (Emphasis::Ghost, Icon::Preview),
    }
}

/// What the preview toggle says: what pressing it does to the Markdown file.
pub(in crate::layout) fn preview_tooltip(shows: MarkdownShows, cx: &App) -> String {
    match shows {
        MarkdownShows::Preview => {
            keymap::with_keys(texts::edit_source(), "toggle_markdown_preview", cx)
        }
        MarkdownShows::Source => {
            keymap::with_keys(texts::preview_markdown(), "toggle_markdown_preview", cx)
        }
    }
}
