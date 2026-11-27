// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.883053
//+ Revised: 	2026/11/24 07:49:24.333118
// -----------------------------------------------------------------------------

//! Draws bullet, numbered and task lists.

use super::{
    RenderContext,
    blocks::{Nesting, margins, render_blocks},
    colors::preview_colors,
};
use crate::{assets::Icon, controls::icon, theme};
use gpui::{AnyElement, div, prelude::*};
use orin_markdown::{Block, Item, ListSpacing, Task};

/// The space between a list marker and its item's text.
const MARKER_GAP: f32 = 6.0;

pub(super) fn list(
    start: Option<u64>,
    items: &[Item],
    id: &str,
    context: &RenderContext,
) -> AnyElement {
    let nested = RenderContext {
        list_depth: context.list_depth + 1,
        spacing: ListSpacing::of(items),
        ..context.clone()
    };
    theme::column()
        .children(items.iter().enumerate().map(|(index, item)| {
            let number = start.map(|first| first + index as u64);
            let marker = marker_cell(marker(item.task, number, context.list_depth), context);
            let above = index
                .checked_sub(1)
                .map_or(0., |previous| item_gap(&items[previous], item, &nested));
            div().mt(theme::scaled(above)).child(list_item(
                marker,
                item,
                &format!("{id}.{index}"),
                &nested,
            ))
        }))
        .into_any_element()
}

/// The space between two items drawn in the `nested` context: in a loose list, the margins at
/// their edges, which collapse out of the items into each other; none in a tight one.
pub(super) fn item_gap(previous: &Item, item: &Item, nested: &RenderContext) -> f32 {
    if nested.spacing == ListSpacing::Tight {
        return 0.;
    }
    let edge = |block: Option<&Block>| {
        block.map_or((0., 0.), |block| margins(block, nested, Nesting::Nested))
    };
    f32::max(edge(previous.blocks.last()).1, edge(item.blocks.first()).0)
}

/// One item: `marker` in the indent, with its blocks beside it, drawn in the `nested` context.
fn list_item(
    marker: impl IntoElement,
    item: &Item,
    id: &str,
    nested: &RenderContext,
) -> AnyElement {
    let content = render_blocks(&item.blocks, id, nested, Nesting::Nested);
    div()
        .flex()
        .child(marker)
        .child(theme::column().flex_1().min_w_0().children(content))
        .into_any_element()
}

/// A task box, the item's number in an ordered list, or a bullet.
fn marker(task: Option<Task>, number: Option<u64>, depth: usize) -> AnyElement {
    let colors = preview_colors();
    match (task, number) {
        // Task boxes are drawn as icons so ticked and empty ones match on every font.
        (Some(Task::Done), _) => icon(Icon::Checked, colors.accent).into_any_element(),
        (Some(Task::Open), _) => icon(Icon::Unchecked, colors.muted).into_any_element(),
        (None, Some(number)) => format!("{number}.").into_any_element(),
        (None, None) => bullet(depth).into_any_element(),
    }
}

/// The marker, right-aligned in the list's indent on the item's first line.
fn marker_cell(marker: AnyElement, context: &RenderContext) -> impl IntoElement {
    div()
        .flex()
        .flex_shrink_0()
        .w(theme::scaled(context.metrics.list_indent))
        .h(theme::scaled(context.metrics.line))
        .items_center()
        .justify_end()
        .pr(theme::scaled(MARKER_GAP))
        .child(marker)
}

/// Disc, circle, then square, as browsers mark nested bullet lists.
pub(super) fn bullet(depth: usize) -> &'static str {
    match depth {
        0 => "•",
        1 => "◦",
        _ => "▪",
    }
}
