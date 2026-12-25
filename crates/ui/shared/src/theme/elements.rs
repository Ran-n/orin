/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:45.497746
+ Revised: 	2026/12/24 22:44:13.531470
*/

//! The flex containers and clipped text every view is built from.

use gpui::{
    Canvas, Div, FontFeatures, ParentElement, ShapedLine, SharedString, Styled, TextAlign, canvas,
    div, point, px,
};
use std::sync::Arc;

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
/// shortens, whose measurement is always its natural width; the text shown is drawn over it, once
/// the box has its width, so the "…" lands where the box ends.
///
/// GPUI decides whether to shorten from the width of each letter by itself, so the copy is measured
/// without kerning: letters drawn closer together ("Fa" in DejaVu Sans) would leave it a box that a
/// text in full seems not to fit.
pub fn ellipsized(text: impl Into<SharedString>) -> Div {
    let text = text.into();
    let mut sizing = div().invisible().whitespace_nowrap().child(text.clone());
    let unkerned = FontFeatures(Arc::new(vec![("kern".into(), 0)]));
    sizing.text_style().get_or_insert_default().font_features = Some(unkerned);
    div()
        .relative()
        .min_w_0()
        .overflow_hidden()
        .child(sizing)
        .child(shortened(text).absolute().top_0().left_0().size_full())
}

/// The first line of `text`, ending with "…" when the element is narrower than it.
///
/// GPUI's own text keeps the length it was once shortened to and draws no more than that when it is
/// measured again with room for all of it: on macOS a card said "Ple" for "Please update".
fn shortened(text: SharedString) -> Canvas<Option<ShapedLine>> {
    canvas(
        move |bounds, window, cx| {
            let line: SharedString = text.lines().next()?.to_owned().into();
            let style = window.text_style();
            let size = style.font_size.to_pixels(window.rem_size());
            let mut runs = vec![style.to_run(line.len())];
            let mut wrapper = cx.text_system().line_wrapper(style.font(), size);
            let line = wrapper.truncate_line(line, bounds.size.width, "…", &mut runs);
            Some(window.text_system().shape_line(line, size, &runs, None))
        },
        |bounds, line, window, cx| {
            let Some(line) = line else {
                return;
            };
            let room = bounds.size.width - line.width;
            let indent = match window.text_style().text_align {
                TextAlign::Left => px(0.),
                TextAlign::Center => room / 2.,
                TextAlign::Right => room,
            };
            let origin = bounds.origin + point(indent, px(0.));
            if let Err(error) = line.paint(origin, window.line_height(), window, cx) {
                tracing::error!(target: "orin::desktop", %error, "A shortened text could not be drawn");
            }
        },
    )
}
