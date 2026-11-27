// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.779253
//+ Revised: 	2026/11/25 19:51:10.279517
// -----------------------------------------------------------------------------

//! The banners under the title bar: an error to act on, and the row every banner shares.

use crate::shared::SharedAccess;
use crate::widgets::{banner, banner_text};
use crate::{
    assets::Icon,
    controls::{ControlSpec, icon},
    theme,
    workspace::{Held, Workspace},
};
use gpui::{AnyElement, Context, prelude::*};

impl Workspace {
    pub(super) fn error_banner(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let message = self.error(cx)?;
        let colors = theme::colors();
        let row = banner(colors.error_surface, colors.error)
            .child(icon(Icon::Error, colors.error))
            .child(banner_text(message.to_owned()))
            .children(self.continue_button(cx))
            .child(self.dismiss_error_button(cx));
        Some(row.into_any_element())
    }

    /// Shown while the banner says what holds the user's action up: go on anyway.
    fn continue_button(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let button = match self.held_in_banner(cx)? {
            Held::Quit | Held::QuitAfterSave => {
                ControlSpec::new("discard-close", &self.controls, cx)
                    .single_press()
                    .text("Discard & close", |view, window, cx| {
                        view.discard_and_close(window, cx)
                    })
            }
            Held::FolderChange(change) => {
                let change = change.clone();
                ControlSpec::new("stop-agents-continue", &self.controls, cx)
                    .single_press()
                    .text("Stop agents & continue", move |view, _, cx| {
                        view.stop_agents_and_change(change.clone(), cx)
                    })
            }
        };
        Some(button)
    }

    fn dismiss_error_button(&self, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new("dismiss-error", &self.controls, cx)
            .tooltip("Dismiss")
            .icon(Icon::Close, |view, _, cx| {
                view.held = None;
                view.clear_error(cx);
                cx.notify();
            })
    }
}
