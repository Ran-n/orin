// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 11:10:00.000000
//+ Revised: 	2026/11/25 19:51:10.505350
// -----------------------------------------------------------------------------

//! The terminal region: its title, and the start, stop and hide controls in its header.

use crate::{
    assets::Icon,
    controls::ControlSpec,
    keymap,
    layout::header_title,
    regions::{RegionParts, TERMINAL_CONTEXT},
    shared::SharedAccess,
    terminal_panel::TerminalPanel,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, div, prelude::*};

impl Workspace {
    pub(super) fn terminal_parts(&self, cx: &Context<Self>) -> RegionParts {
        let header = vec![
            header_title("Terminal"),
            div().flex_1().into_any_element(),
            self.terminal_start(cx),
            self.terminal_stop(cx),
            self.terminal_close(cx),
        ];
        RegionParts {
            header,
            body: div()
                .size_full()
                .key_context(TERMINAL_CONTEXT)
                .child(self.terminal.clone())
                .into_any_element(),
            panel_ground: false,
        }
    }

    fn terminal_start(&self, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new("terminal-start", &self.controls, cx)
            .enabled(self.terminal.read(cx).can_start(cx))
            .tooltip("Start shell")
            .icon(Icon::Start, |view, _, cx| {
                view.terminal.update(cx, TerminalPanel::launch)
            })
    }

    fn terminal_stop(&self, cx: &Context<Self>) -> AnyElement {
        let running = self.terminal.read(cx).running(cx);
        ControlSpec::new("terminal-stop", &self.controls, cx)
            .single_press()
            .enabled(running && !self.closing(cx))
            .tooltip("Stop shell")
            .icon(Icon::Stop, |view, _, cx| {
                view.terminal.update(cx, TerminalPanel::stop)
            })
    }

    fn terminal_close(&self, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new("terminal-close", &self.controls, cx)
            .enabled(!self.closing(cx))
            .tooltip(keymap::with_keys(
                "Hide the terminal",
                "toggle_terminal",
                cx,
            ))
            .icon(Icon::Close, |view, window, cx| {
                view.toggle_terminal(window, cx)
            })
    }
}
