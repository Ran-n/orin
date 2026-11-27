// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:45.497746
//+ Revised: 	2026/11/17 17:55:46.682557
// -----------------------------------------------------------------------------

//! The flex containers and clipped text every view is built from.

use gpui::{Div, ParentElement, SharedString, Styled, div};

pub fn column() -> Div {
    div().flex().flex_col().min_h_0().min_w_0()
}

pub fn row() -> Div {
    div().flex().items_center().min_w_0()
}

/// Single-line text that fills the remaining width and is clipped at its edge.
///
/// GPUI 0.2.2 only adds "…" when a text's width is known while it is measured, which is not the
/// case inside these flex rows, so long names are clipped rather than ellipsised; show the full
/// value in a tooltip where it matters.
pub fn clipped(text: impl Into<SharedString>) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .child(text.into())
}
