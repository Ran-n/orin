// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:05.431694
//+ Revised: 	2026/11/26 15:30:45.683303
// -----------------------------------------------------------------------------

//! Draws Markdown blocks: a file's preview and an agent's replies.
//!
//! The look follows VS Code's built-in Markdown preview (its `markdown.css`): 14 px text on a
//! 22 px line with 26 px side padding, browser heading sizes with normal-weight h1–h3 and a rule
//! under h1, code blocks with 16 px padding on a darker ground, quotes with a 5 px left bar,
//! tables ruled between rows, and bullets that change with depth. Block margins collapse as they
//! do in a browser.

mod blocks;
mod code;
mod colors;
mod inline;
#[cfg(all(test, feature = "test-support"))]
mod link_tests;
mod links;
mod list;
mod long_code;
#[cfg(test)]
mod long_code_tests;
mod metrics;
#[cfg(test)]
mod preview_list_tests;
mod table;
#[cfg(test)]
mod tests;
mod tokens;

pub use links::Links;

use crate::{
    controls::{Scroll, reveals_in_list},
    theme,
};
use blocks::{BlockRun, Nesting, render_block_at, render_blocks};
#[cfg(test)]
pub(crate) use colors::code_grounds;
use gpui::{
    AnyElement, App, ListAlignment, ListOffset, ListState, Window, div, list, prelude::*, px, rgb,
};
use metrics::{MESSAGE, Metrics, PREVIEW};
use orin_markdown::{Block, ListSpacing};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

const SIDE_PADDING: f32 = 26.0;
const EMPTY_FILE: &str = "This file is empty.";
/// How far beyond the visible rows the preview lays blocks out, so scrolling doesn't show gaps.
const OVERDRAW: f32 = 600.0;

/// Opens a link's destination when it is clicked, or by a key.
pub type LinkOpener = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Said when a link leads outside the project, which Orin doesn't open.
pub const LINK_OUTSIDE_PROJECT: &str =
    "That link leads outside the project, so Orin can't open it.";

/// Said when a link is an address Orin doesn't open, such as another scheme or a broken escape.
pub const LINK_UNOPENABLE: &str = "Orin can't open this kind of link.";

/// What blocks need while drawing: their sizes, what an opened link does, and how deep in
/// lists they sit.
#[derive(Clone)]
struct RenderContext {
    metrics: &'static Metrics,
    links: Links,
    list_depth: usize,
    /// How the list being drawn, if any, spaces its items.
    spacing: ListSpacing,
}

/// A file's preview drawn as a virtual list: only the blocks on screen (and a margin around
/// them) are laid out each frame, so resizing or scrolling a long file costs what a short one
/// does. The Code view keeps one and hands it each parse.
pub struct PreviewList {
    state: ListState,
    /// The file and parse the list was last sized for.
    shown: RefCell<Option<(PathBuf, Rc<[Block]>)>>,
}

impl Default for PreviewList {
    fn default() -> Self {
        Self {
            state: ListState::new(0, ListAlignment::Top, px(OVERDRAW)),
            shown: RefCell::new(None),
        }
    }
}

impl PreviewList {
    /// `blocks`, the parse of `file`, as a scrolling list; `links` opens its links. A new parse of the same file keeps the scroll position; another file
    /// starts at its top.
    pub fn element(&self, file: &Path, blocks: Rc<[Block]>, links: Links) -> AnyElement {
        self.follow(file, &blocks);
        let context = RenderContext {
            metrics: &PREVIEW,
            links,
            list_depth: 0,
            spacing: ListSpacing::Tight,
        };
        let rows = list(self.state.clone(), move |index, _, _| {
            preview_item(&blocks, index, &context)
        });
        reveals_in_list(div().id("preview-list"), &self.state)
            .size_full()
            .child(rows.size_full())
            .into_any_element()
    }

    /// Scroll the preview by a key: a line or a page of its height, or to either end.
    pub fn scroll(&self, step: Scroll) {
        let line = theme::metric(PREVIEW.line);
        let page = f32::from(self.state.viewport_bounds().size.height);
        let top = |item_ix| ListOffset {
            item_ix,
            offset_in_item: px(0.),
        };
        match step {
            Scroll::Up => self.state.scroll_by(px(-line)),
            Scroll::Down => self.state.scroll_by(px(line)),
            Scroll::PageUp => self.state.scroll_by(px(-page)),
            Scroll::PageDown => self.state.scroll_by(px(page)),
            Scroll::Start => self.state.scroll_to(top(0)),
            Scroll::End => {
                let count = self
                    .shown
                    .borrow()
                    .as_ref()
                    .map_or(0, |(_, blocks)| blocks.len());
                self.state.scroll_to(top(count));
            }
        }
    }

    /// Size the list for `blocks` when they aren't the ones it shows.
    fn follow(&self, file: &Path, blocks: &Rc<[Block]>) {
        let mut shown = self.shown.borrow_mut();
        let count = item_count(blocks);
        match shown.as_ref() {
            Some((path, last)) if path == file && Rc::ptr_eq(last, blocks) => return,
            Some((path, _)) if path == file => {
                let mut top = self.state.logical_scroll_top();
                top.item_ix = top.item_ix.min(count - 1);
                self.state.reset(count);
                self.state.scroll_to(top);
            }
            _ => self.state.reset(count),
        }
        *shown = Some((file.to_path_buf(), blocks.clone()));
    }
}

/// An empty file still has one row: the note standing in for it.
fn item_count(blocks: &[Block]) -> usize {
    blocks.len().max(1)
}

/// Row `index` of the preview: one outermost block with the page's side padding, the last one
/// with the space under the page.
fn preview_item(blocks: &[Block], index: usize, context: &RenderContext) -> AnyElement {
    let colors = colors::preview_colors();
    let content = if blocks.is_empty() {
        empty_note(colors.muted)
    } else {
        let run = BlockRun {
            blocks,
            id: "md",
            nesting: Nesting::Outermost,
        };
        render_block_at(run, index, context)
    };
    // Full width: a list lays a row out at its content's width otherwise, and quotes, tables
    // and code blocks would shrink to their text.
    theme::column()
        .w_full()
        .px(theme::scaled(SIDE_PADDING))
        .when(index + 1 == item_count(blocks), |row| {
            row.pb(theme::scaled(PREVIEW.paragraph))
        })
        .text_size(theme::scaled(PREVIEW.text))
        .line_height(theme::scaled(PREVIEW.line))
        .text_color(rgb(colors.text))
        .child(content)
        .into_any_element()
}

fn empty_note(color: u32) -> AnyElement {
    div()
        .mt(theme::scaled(PREVIEW.paragraph))
        .text_color(rgb(color))
        .child(EMPTY_FILE)
        .into_any_element()
}

/// The blocks of one message in a conversation, drawn with [`MESSAGE`] sizes. The first and
/// last block keep no outer margin, so the caller spaces messages itself. `id` must be unique
/// among the messages on screen; `links` opens its links.
pub fn message_blocks(blocks: &[Block], id: &str, links: Links) -> AnyElement {
    let context = RenderContext {
        metrics: &MESSAGE,
        links,
        list_depth: 0,
        spacing: ListSpacing::Tight,
    };
    theme::column()
        .text_size(theme::scaled(MESSAGE.text))
        .line_height(theme::scaled(MESSAGE.line))
        .children(render_blocks(blocks, id, &context, Nesting::Nested))
        .into_any_element()
}

/// Block `index` of one message alone, drawn as [`message_blocks`] draws it among the others (the
/// same margins and sizes), so a conversation drawn as a virtual list can lay out only the blocks
/// on screen. `index` must be within `blocks`.
pub fn message_block(blocks: &[Block], index: usize, id: &str, links: Links) -> AnyElement {
    let context = RenderContext {
        metrics: &MESSAGE,
        links,
        list_depth: 0,
        spacing: ListSpacing::Tight,
    };
    let run = BlockRun {
        blocks,
        id,
        nesting: Nesting::Nested,
    };
    theme::column()
        .text_size(theme::scaled(MESSAGE.text))
        .line_height(theme::scaled(MESSAGE.line))
        .child(render_block_at(run, index, &context))
        .into_any_element()
}
