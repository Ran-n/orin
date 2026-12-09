// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:34.420209
//+ Revised: 	2026/11/30 03:59:34.420209
// -----------------------------------------------------------------------------

//! What the user chooses about the sync: the switch, "Delete synced preferences", "Keep this
//! computer's instead" and dismissing it, and what signing out forgets.

use super::{Asked, SyncJob, SyncStatus, Syncer};
use crate::preferences::{apply, from_settings};
use orin_settings::WorkspaceSettings;
use std::time::Instant;

impl Syncer {
    /// The switch on: the account's preferences are fetched and merged.
    pub fn turn_on(&mut self, settings: &mut WorkspaceSettings, now: Instant) -> Option<SyncJob> {
        settings.account.sync = true;
        self.status = SyncStatus::NotYet;
        self.start(settings, now)
    }

    /// The switch off: nothing is sent or applied, and the account's copy stays.
    pub fn turn_off(&mut self, settings: &mut WorkspaceSettings) {
        settings.account.sync = false;
        self.status = SyncStatus::Off;
        self.due = None;
        self.retry = None;
    }

    /// "Delete synced preferences": the account's copy is emptied, and the switch turned off.
    pub fn delete(&mut self, settings: &mut WorkspaceSettings) -> SyncJob {
        self.turn_off(settings);
        forget(settings);
        self.in_flight = Some((Asked::Fetch, None));
        SyncJob::Delete
    }

    /// "Keep this computer's instead": its preferences from before the first sync come back, and
    /// are sent at once.
    pub fn keep_this_computers(
        &mut self,
        settings: &mut WorkspaceSettings,
        now: Instant,
    ) -> Option<SyncJob> {
        let mine = settings.account.before_sync.take()?;
        let applied = apply(&mine, settings, self.system);
        tracing::info!(target: "orin::account", changed = ?applied.changed, "This computer's preferences were put back");
        self.seen = from_settings(settings, self.system);
        if !self.running(settings) || self.in_flight.is_some() {
            self.due = Some(now);
            return None;
        }
        self.save(settings)
    }

    /// Dismiss "Your account's preferences were applied".
    pub fn dismiss(&mut self, settings: &mut WorkspaceSettings) {
        settings.account.before_sync = None;
    }

    /// Signed out: the preferences stay on this computer; what was synced with the account goes.
    pub fn signed_out(&mut self, settings: &mut WorkspaceSettings) {
        forget(settings);
        *self = Self::new(settings, self.system);
    }
}

/// What this computer kept of the account's preferences.
fn forget(settings: &mut WorkspaceSettings) {
    settings.account.base = None;
    settings.account.revision = None;
    settings.account.before_sync = None;
}
