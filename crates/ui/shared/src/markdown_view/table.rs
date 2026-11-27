// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:44.093434
//+ Revised: 	2026/11/18 13:05:09.375661
// -----------------------------------------------------------------------------

//! Draws tables: a bold header ruled below, and rules between the rows after it.

use super::{RenderContext, colors::preview_colors, inline::render_inline};
use crate::theme;
use gpui::{AnyElement, Div, FontWeight, div, prelude::*, rgb};
use orin_markdown::Inline;

const CELL_PADDING_X: f32 = 10.0;
const CELL_PADDING_Y: f32 = 5.0;

pub(super) fn table(rows: &[Vec<Inline>], id: &str, context: &RenderContext) -> AnyElement {
    theme::column()
        .children(
            rows.iter()
                .enumerate()
                .map(|(index, row)| table_row(row, index, &format!("{id}.{index}"), context)),
        )
        .into_any_element()
}

fn table_row(row: &[Inline], index: usize, id: &str, context: &RenderContext) -> Div {
    let rule = rgb(preview_colors().rule);
    div()
        .flex()
        // th: bold, aligned to the start, ruled below; rows after the first are ruled above.
        .when(index == 0, |header| {
            header
                .font_weight(FontWeight::BOLD)
                .border_b_1()
                .border_color(rule)
        })
        .when(index > 1, |line| line.border_t_1().border_color(rule))
        .children(
            row.iter()
                .enumerate()
                .map(|(cell_index, cell)| table_cell(cell, &format!("{id}.{cell_index}"), context)),
        )
}

/// One cell: its text with the table's padding around it.
fn table_cell(cell: &Inline, id: &str, context: &RenderContext) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .px(theme::scaled(CELL_PADDING_X))
        .py(theme::scaled(CELL_PADDING_Y))
        .child(render_inline(cell, id, context))
}
