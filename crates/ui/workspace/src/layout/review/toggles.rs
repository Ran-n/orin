// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:04:29.328814
//+ Revised: 	2026/11/23 16:00:49.033662
// -----------------------------------------------------------------------------

//! The review's and documents' toggle buttons: the look and the tooltip each one shows. The
//! headers and the Markdown breadcrumb use them, so the two always name the same action the same way.

use crate::{assets::Icon, code_view::CodeView, controls::Emphasis, keymap};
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
        ReviewWidth::Wide => {
            keymap::with_keys("Show the conversation again", "toggle_wide_review", cx)
        }
        ReviewWidth::Beside => {
            keymap::with_keys("Widen over the conversation", "toggle_wide_review", cx)
        }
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
        MarkdownShows::Preview => keymap::with_keys("Edit source", "toggle_markdown_preview", cx),
        MarkdownShows::Source => {
            keymap::with_keys("Preview Markdown", "toggle_markdown_preview", cx)
        }
    }
}
