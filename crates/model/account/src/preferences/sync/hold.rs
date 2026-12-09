// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:34.494128
//+ Revised: 	2026/11/30 03:59:34.494128
// -----------------------------------------------------------------------------

//! A layout the account chose waits while the window can't switch (a permission request or an
//! unsaved edit is on screen): the settings keep this computer's layout, the document the
//! account's, and the switch happens once the window says it can.

use super::Syncer;

/// Whether the window can switch its layout now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    Free,
    /// A permission request or an unsaved edit is on screen.
    Busy,
}
use crate::preferences::apply_quietly;
use orin_settings::WorkspaceSettings;
use serde_json::json;

impl Syncer {
    /// Whether the window can switch its layout now; set before each answer and on each tick.
    pub fn set_layout(&mut self, window: Window) {
        self.layout_busy = window == Window::Busy;
    }

    /// A layout waiting to switch.
    pub fn layout_waiting(&self) -> bool {
        self.held_layout.is_some()
    }

    /// The layout an answer applied, put back while the window can't switch.
    pub(super) fn hold_back(&mut self, was: &WorkspaceSettings, settings: &mut WorkspaceSettings) {
        if !self.layout_busy || was.layout.kind == settings.layout.kind {
            return;
        }
        tracing::info!(target: "orin::account", "A synced layout waits until the window can switch");
        self.held_layout = Some(json!(settings.layout.kind));
        settings.layout.kind = was.layout.kind;
    }

    /// The waiting layout switched to, once the window can; whether it was.
    pub fn release_layout(&mut self, settings: &mut WorkspaceSettings) -> bool {
        if self.layout_busy || !self.running(settings) {
            return false;
        }
        let Some(layout) = self.held_layout.take() else {
            return false;
        };
        apply_quietly(&json!({"layout": layout}), settings, self.system);
        tracing::info!(target: "orin::account", "The synced layout switched");
        // Synced, not the user's change; any other change still waiting is still to send.
        self.before["layout"] = layout.clone();
        self.seen["layout"] = layout;
        true
    }
}
