// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:34.811287
//+ Revised: 	2026/11/30 03:59:34.811287
// -----------------------------------------------------------------------------

//! When the sync asks: the window regained, the settings changed (sent once the changes stop), a
//! timer gone off, Retry pressed, and the quit.

use super::{Asked, QUIET, REFETCH, SyncJob, Syncer};
use crate::preferences::from_settings;
use orin_settings::WorkspaceSettings;
use std::time::Instant;

impl Syncer {
    /// The window came back: fetch again when the last fetch is 5 minutes old.
    pub fn focused(&mut self, settings: &WorkspaceSettings, now: Instant) -> Option<SyncJob> {
        // Before the first fetch, which start-up and a sign-in make, there is nothing to refresh.
        let stale = self
            .fetched_at
            .is_some_and(|at| now.duration_since(at) >= REFETCH);
        if !stale || !self.running(settings) || self.in_flight.is_some() || self.due.is_some() {
            return None;
        }
        self.fetch(now)
    }

    /// The settings changed: when a synced field did, it is sent once the changes stop. Whether
    /// a send was scheduled comes back.
    pub fn changed(&mut self, settings: &WorkspaceSettings, now: Instant) -> bool {
        let fields = from_settings(settings, self.system);
        if fields == self.seen {
            return false;
        }
        self.seen = fields;
        if !self.running(settings) || settings.account.username.is_none() {
            return false;
        }
        self.due = Some(now + QUIET);
        true
    }

    /// A timer went off: send a change that is due, or retry a failure that is.
    pub fn tick(&mut self, settings: &WorkspaceSettings, now: Instant) -> Option<SyncJob> {
        if !self.running(settings) || self.in_flight.is_some() {
            return None;
        }
        if let Some((asked, at)) = self.retry
            && at <= now
        {
            self.retry = None;
            return match asked {
                Asked::Fetch => self.fetch(now),
                Asked::Save => self.save(settings),
            };
        }
        let due = self.due.is_some_and(|due| due <= now) && self.retry.is_none();
        due.then(|| self.save(settings)).flatten()
    }

    /// What to send at quit: a change not sent yet.
    pub fn last_send(&mut self, settings: &WorkspaceSettings) -> Option<SyncJob> {
        let waiting =
            self.due.is_some() || self.retry.is_some_and(|(asked, _)| asked == Asked::Save);
        (waiting && self.running(settings) && self.in_flight.is_none())
            .then(|| self.save(settings))
            .flatten()
    }

    /// Retry: try again now.
    pub fn retry_now(&mut self, settings: &WorkspaceSettings, now: Instant) -> Option<SyncJob> {
        let (asked, _) = self.retry?;
        self.retry = Some((asked, now));
        self.tick(settings, now)
    }
}
