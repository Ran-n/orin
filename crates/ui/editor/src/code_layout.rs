// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:28:14.881191
//+ Revised: 	2026/11/24 04:29:17.721412
// -----------------------------------------------------------------------------

//! The Code view's drawing: the viewer modes above the selected file, editable in place, or
//! its unstaged or staged Git diff.

mod content;
mod markdown_preview;

pub use content::NO_CHANGES;

use super::{
    assets::Icon,
    code_view::{CODE_CONTEXT, CodeView},
    controls::{ControlSpec, Emphasis},
    shared::SharedAccess,
    theme,
    widgets::empty_state,
};
use gpui::{AnyElement, Context, Window, div, prelude::*, px, rgb};
use orin_settings::ViewerMode;

const MODE_BAR_HEIGHT: f32 = 28.0;
/// The space around and between the choices of the segmented control.
const SEGMENT_GAP: f32 = 2.0;
const NO_FILE: &str = "Select a file in Files to view or edit it here.";

impl Render for CodeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.open_file(cx).is_none() {
            return empty_state(Icon::Code, NO_FILE);
        }
        self.hand_keyboard_to_editor(window, cx);
        let modes = theme::row()
            .h(theme::scaled(MODE_BAR_HEIGHT))
            .px_2()
            .border_b_1()
            .border_color(rgb(theme::colors().border))
            .child(self.viewer_modes(cx));
        theme::column()
            .flex_1()
            .key_context(CODE_CONTEXT)
            .track_focus(self.focus())
            .on_key_down(cx.listener(Self::scroll_key))
            .child(modes)
            .child(div().flex_1().min_h_0().child(self.code_content(cx)))
            .into_any_element()
    }
}

impl CodeView {
    /// File / Unstaged / Staged as one segmented control: every choice visible, the current one marked.
    fn viewer_modes(&self, cx: &Context<Self>) -> AnyElement {
        theme::row()
            .flex_shrink_0()
            .p(px(SEGMENT_GAP))
            .gap(px(SEGMENT_GAP))
            .rounded(theme::scaled(theme::RADIUS + 1.))
            .bg(rgb(theme::colors().background))
            .children(ViewerMode::ALL.map(|mode| self.viewer_mode_button(mode, cx)))
            .into_any_element()
    }

    fn viewer_mode_button(&self, mode: ViewerMode, cx: &Context<Self>) -> AnyElement {
        let emphasis = if self.viewer_mode(cx) == mode {
            Emphasis::Selected
        } else {
            Emphasis::Normal
        };
        ControlSpec::new(
            self.control_id(&format!("view-{}", mode.key())),
            &self.controls,
            cx,
        )
        .enabled(!self.closing(cx))
        .emphasis(emphasis)
        .text(mode.label(), move |view, _, cx| {
            view.set_viewer_mode(mode, cx)
        })
    }
}
