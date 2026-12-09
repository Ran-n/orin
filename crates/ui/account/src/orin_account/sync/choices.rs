// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.884398
//+ Revised: 	2026/11/30 03:59:35.884398
// -----------------------------------------------------------------------------

//! The card's choices about the sync: the switch, Retry, "Keep this computer's instead" and its
//! dismissal, and "Delete synced preferences".

use super::{OrinAccount, now};
use crate::shared::SharedAccess;
use gpui::Context;
use orin_account::Syncer;

impl OrinAccount {
    /// The "Sync preferences" switch: on fetches and merges at once; off sends and applies
    /// nothing, and the account's copy stays.
    pub fn toggle_sync(&mut self, cx: &mut Context<Self>) {
        let on = !self.settings(cx).account.sync;
        tracing::info!(target: "orin::account", on, "Preferences sync switched");
        let at = now(cx);
        let job = self
            .with_settings(cx, |syncer, settings| {
                if on {
                    syncer.turn_on(settings, at)
                } else {
                    syncer.turn_off(settings);
                    None
                }
            })
            .flatten();
        if self.flow.signed_in() {
            self.send_sync(job, cx);
        }
        self.schedule(cx);
        cx.notify();
    }

    /// Retry: the failed request again, now.
    pub fn retry_sync(&mut self, cx: &mut Context<Self>) {
        let job = self.syncer.retry_now(self.settings(cx), now(cx));
        self.send_sync(job, cx);
        cx.notify();
    }

    /// "Keep this computer's instead": its preferences from before the first sync, back and sent.
    pub fn keep_this_computers(&mut self, cx: &mut Context<Self>) {
        let at = now(cx);
        let job = self
            .with_settings(cx, |syncer, settings| {
                syncer.keep_this_computers(settings, at)
            })
            .flatten();
        self.send_sync(job, cx);
        self.schedule(cx);
        cx.notify();
    }

    /// Dismiss "Your account's preferences were applied".
    pub fn dismiss_sync(&mut self, cx: &mut Context<Self>) {
        self.with_settings(cx, Syncer::dismiss);
        cx.notify();
    }

    /// "Delete synced preferences": the account's copy is emptied and the switch turned off.
    pub fn delete_synced(&mut self, cx: &mut Context<Self>) {
        if !self.flow.signed_in() {
            return;
        }
        tracing::info!(target: "orin::account", "Deleting the synced preferences");
        let job = self.with_settings(cx, Syncer::delete);
        self.send_sync(job, cx);
        cx.notify();
    }
}
