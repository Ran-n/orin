/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:45.497746
+ Revised: 	2026/12/02 16:35:31.195620
*/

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

/// Single-line text that takes the width it needs while there is room, and ends with "…" where
/// it is cut when there isn't: it is never cut through a letter. Shrink it as a flex item.
///
/// GPUI 0.2.2 measures a text several times in one layout and may hand back an earlier, narrower
/// measurement (see [`clipped`]). So the box is sized by an invisible copy that never wraps or
/// shortens, whose measurement is always its natural width; the text shown lies over it, as wide
/// as the box, and may wrap, clamped to one line, so each width it is measured at counts and the
/// "…" lands where the box ends.
pub fn ellipsized(text: impl Into<SharedString>) -> Div {
    let text = text.into();
    let sizing = div().invisible().whitespace_nowrap().child(text.clone());
    let shown = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .whitespace_normal()
        .line_clamp(1)
        .text_ellipsis()
        .child(text);
    div()
        .relative()
        .min_w_0()
        .overflow_hidden()
        .child(sizing)
        .child(shown)
}
