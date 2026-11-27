// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 20:09:41.378144
//+ Revised: 	2026/11/21 19:21:53.091946
// -----------------------------------------------------------------------------

//! The window's own caption, merged into the title bar as VS Code does: the bar's empty space
//! moves the window (double-click maximises), and on Windows the minimise, maximise and close
//! buttons sit at its right end. Windows does the work itself through hit testing, so snap
//! layouts, Aero shake and the system menu behave as on any window. macOS keeps its traffic
//! lights inside the bar; Linux keeps the desktop's own title bar.

use crate::theme;
use gpui::{AnyElement, Window, div, prelude::*};

/// Room on the left for macOS's traffic lights, in logical pixels.
pub const TRAFFIC_LIGHTS_WIDTH: f32 = 72.0;
/// Where macOS draws its traffic lights in the bar, from its top-left corner.
pub const TRAFFIC_LIGHT_X: f32 = 12.0;
pub const TRAFFIC_LIGHT_Y: f32 = 11.0;
/// Whether Orin draws the window's caption itself on this platform.
pub const OWN_CAPTION: bool = cfg!(any(target_os = "windows", target_os = "macos"));

/// Empty title-bar space that moves the window; `flex_1`, so it takes what the buttons leave.
pub fn drag_space(id: &'static str) -> AnyElement {
    let space = div().id(id).flex_1().h_full().min_w_0();
    #[cfg(target_os = "windows")]
    let space = space.window_control_area(gpui::WindowControlArea::Drag);
    #[cfg(target_os = "macos")]
    let space = space.on_click(|event, window, _| {
        if event.click_count() == 2 {
            window.titlebar_double_click();
        }
    });
    space.into_any_element()
}

/// The left padding the bar keeps clear of the system's own buttons.
pub fn caption_inset() -> f32 {
    if cfg!(target_os = "macos") {
        TRAFFIC_LIGHTS_WIDTH
    } else {
        0.
    }
}

/// Minimise, maximise (or restore) and close, at the bar's right end; only on Windows.
pub fn window_controls(window: &Window) -> Option<AnyElement> {
    if !cfg!(target_os = "windows") {
        return None;
    }
    Some(
        theme::row()
            .h_full()
            .flex_shrink_0()
            .children(caption_buttons(window))
            .into_any_element(),
    )
}

#[cfg(target_os = "windows")]
mod caption {
    use super::*;
    use gpui::{Div, Stateful, WindowControlArea, rgb};

    /// Glyphs from Segoe MDL2 Assets, the icon font Windows draws its own caption buttons with.
    const MINIMIZE: &str = "\u{e921}";
    const MAXIMIZE: &str = "\u{e922}";
    const RESTORE: &str = "\u{e923}";
    const CLOSE: &str = "\u{e8bb}";
    const GLYPH_FONT: &str = "Segoe MDL2 Assets";
    const GLYPH_SIZE: f32 = 10.0;
    /// Windows' caption buttons are 46 px wide.
    const BUTTON_WIDTH: f32 = 46.0;
    /// The close button's hover colour and glyph colour, as Windows draws them in every theme.
    const CLOSE_HOVER: u32 = 0xc42b1c;
    const CLOSE_HOVER_TEXT: u32 = 0xffffff;

    fn button(id: &'static str, glyph: &'static str, area: WindowControlArea) -> Stateful<Div> {
        let colors = theme::colors();
        div()
            .id(id)
            .h_full()
            .w(theme::scaled(BUTTON_WIDTH))
            .flex()
            .items_center()
            .justify_center()
            .font_family(GLYPH_FONT)
            .text_size(theme::scaled(GLYPH_SIZE))
            .text_color(rgb(colors.soft_text))
            .window_control_area(area)
            .child(glyph)
    }

    /// The three buttons; the middle one restores `window` while it is maximised.
    pub(super) fn caption_buttons(window: &Window) -> Vec<AnyElement> {
        let hover = theme::colors().hover;
        let size = if window.is_maximized() {
            RESTORE
        } else {
            MAXIMIZE
        };
        vec![
            button("window-minimize", MINIMIZE, WindowControlArea::Min)
                .hover(move |style| style.bg(rgb(hover)))
                .into_any_element(),
            button("window-maximize", size, WindowControlArea::Max)
                .hover(move |style| style.bg(rgb(hover)))
                .into_any_element(),
            button("window-close", CLOSE, WindowControlArea::Close)
                .hover(|style| style.bg(rgb(CLOSE_HOVER)).text_color(rgb(CLOSE_HOVER_TEXT)))
                .into_any_element(),
        ]
    }
}

#[cfg(target_os = "windows")]
use caption::caption_buttons;

#[cfg(not(target_os = "windows"))]
fn caption_buttons(_window: &Window) -> Vec<AnyElement> {
    Vec::new()
}
