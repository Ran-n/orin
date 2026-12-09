/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 20:25:18.739694
+ Revised: 	2026/12/02 16:35:31.256351
*/

//! Headings and rows of text the components and the shell draw alike: a region's title, a
//! setting with its explanation, the running version, and the width a page may use.

use crate::theme;
use gpui::{AnyElement, Div, FontWeight, SharedString, div, prelude::*, rgb};

/// A region's name in its header, small and uppercase, as VS Code's panel titles.
pub fn header_title(text: &str) -> AnyElement {
    theme::clipped(text.to_uppercase())
        .ml_1()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(theme::colors().soft_text))
        .into_any_element()
}

/// One setting: a name, a sentence about it (none when empty), and its control below.
pub fn setting(
    name: &'static str,
    description: impl Into<SharedString>,
    control: AnyElement,
) -> AnyElement {
    theme::column()
        .gap_2()
        .child(section_heading(name, description, None))
        .child(control)
        .into_any_element()
}

/// A part of a page with a name and the sentence about it (none when empty), as a setting is
/// named, with `action` (such as Check again) at the right end of the name's line.
pub fn section_heading(
    name: &'static str,
    description: impl Into<SharedString>,
    action: Option<AnyElement>,
) -> Div {
    let colors = theme::colors();
    let title = div()
        .flex_1()
        .min_w_0()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(colors.text))
        .child(name);
    theme::column()
        .w_full()
        .gap_2()
        .child(theme::row().gap_2().child(title).children(action))
        .children(explanation(description, colors.muted))
}

/// A setting's sentence in the muted colour, or none when the setting has no description.
fn explanation(description: impl Into<SharedString>, muted: u32) -> Option<Div> {
    let description: SharedString = description.into();
    (!description.is_empty()).then(|| {
        div()
            .w_full()
            .whitespace_normal()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(muted))
            .child(description)
    })
}

/// Which Orin is running: its `version` and the build ("for x86_64-pc-windows-msvc", or "built
/// from source"), shown in Settings › About and › Updates.
pub fn version_setting(version: &str) -> AnyElement {
    let built = orin_update::target::release_target()
        .map_or("built from source".to_owned(), |target| {
            format!("for {target}")
        });
    setting(
        "Version",
        "The version of Orin you are running, and which build it is.",
        div()
            .text_color(rgb(theme::colors().text))
            .child(format!("Orin {version} · {built}"))
            .into_any_element(),
    )
}

/// The width left for pages and regions: the whole window.
pub fn page_width(window: &gpui::Window) -> f32 {
    f32::from(window.viewport_size().width).max(0.)
}
