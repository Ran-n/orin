/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:23:04.826722
+ Revised: 	2026/12/27 03:23:04.826722
*/

//! The languages' flags, drawings that ship with Orin: Windows shows flag emoji as two letters.
//!
//! English is the United Kingdom's, cut at both ends to the shape of the others, and Galician is
//! Galicia's without the coat of arms.

use crate::theme;
use gpui::{Div, div, img, prelude::*, px, rgb};
use orin_i18n::Language;

const UNITED_KINGDOM: (&str, &[u8]) = (
    "flags/gb.svg",
    include_bytes!("../../../../../assets/flags/gb.svg"),
);
const GALICIA: (&str, &[u8]) = (
    "flags/gl.svg",
    include_bytes!("../../../../../assets/flags/gl.svg"),
);

/// The flag files, by asset path.
pub(super) const FILES: [(&str, &[u8]); 2] = [UNITED_KINGDOM, GALICIA];

/// Every flag is drawn three wide by two high.
const WIDTH: f32 = 18.0;
const HEIGHT: f32 = 12.0;
const BORDER: f32 = 1.0;

fn path(language: Language) -> &'static str {
    match language {
        Language::English => UNITED_KINGDOM.0,
        Language::Galician => GALICIA.0,
    }
}

/// The flag of `language`, with a thin border so a white one has an edge on a light page.
pub fn flag(language: Language) -> Div {
    let border = px(BORDER * 2.);
    div()
        .flex_shrink_0()
        .w(theme::scaled(WIDTH) + border)
        .h(theme::scaled(HEIGHT) + border)
        .border_1()
        .border_color(rgb(theme::colors().border))
        .child(
            img(path(language))
                .w(theme::scaled(WIDTH))
                .h(theme::scaled(HEIGHT)),
        )
}
