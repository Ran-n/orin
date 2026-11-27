// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:29.922388
//+ Revised: 	2026/11/24 07:50:33.442642
// -----------------------------------------------------------------------------

//! The person's choices about updates: automatic checks, skipping a version, hiding the banner.

use super::{CheckKind, UpdateBar, next_check_delay, now};
use crate::shared::SharedAccess;
use gpui::Context;
use orin_update::check::UpdateStatus;

impl UpdateBar {
    pub fn toggle_update_checks(&mut self, cx: &mut Context<Self>) {
        let delay = self.edit_settings(cx, |settings| {
            let updates = &mut settings.updates;
            updates.check_automatically = !updates.check_automatically;
            next_check_delay(updates.last_check, now())
        });
        // Turning checks off ends the wait for the next one.
        self.schedule_update_check(delay, cx);
        cx.notify();
    }

    /// Hide the offered version until a newer one appears.
    pub fn skip_update(&mut self, cx: &mut Context<Self>) {
        let Some(version) = self.state.offered().cloned() else {
            return;
        };
        self.shared.as_mut(cx).settings.updates.skipped_version = Some(version.to_string());
        self.state.status = Some(UpdateStatus::Skipped(version));
        self.changed(cx);
    }

    /// Offer the skipped version again, and check at once so the banner can show it.
    pub fn unskip_update(&mut self, cx: &mut Context<Self>) {
        if self
            .shared
            .as_mut(cx)
            .settings
            .updates
            .skipped_version
            .take()
            .is_none()
        {
            return;
        }
        if matches!(self.state.status, Some(UpdateStatus::Skipped(_))) {
            self.state.status = None;
        }
        self.changed(cx);
        self.check_for_updates(CheckKind::Manual, cx);
    }

    /// Hide the banner until the next start.
    pub fn dismiss_update(&mut self, cx: &mut Context<Self>) {
        self.state.dismissed = true;
        cx.notify();
    }
}
