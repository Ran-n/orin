// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 20:25:18.567975
//+ Revised: 	2026/11/25 19:51:08.385227
// -----------------------------------------------------------------------------

//! The row every banner under the title bar shares, and its message.

use crate::theme;
use gpui::{AnyElement, Div, div, prelude::*, rgb};

/// A banner's row, in the colours of its kind.
pub fn banner(surface: u32, text: u32) -> Div {
    theme::row()
        .flex_shrink_0()
        .px_3()
        .py_1()
        .gap_2()
        .bg(rgb(surface))
        .text_color(rgb(text))
}

/// The strip along the bottom of a view, which says what went wrong there.
pub fn error_strip(error: String) -> Div {
    div()
        .absolute()
        .bottom_0()
        .w_full()
        .bg(rgb(theme::colors().panel))
        .p_2()
        .text_color(rgb(theme::colors().error))
        .child(error)
}

/// A banner's message, which wraps and pushes the buttons to the right.
pub fn banner_text(text: String) -> AnyElement {
    div()
        .flex_1()
        .whitespace_normal()
        .child(text)
        .into_any_element()
}
