// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:34.887482
//+ Revised: 	2026/11/30 03:59:34.887482
// -----------------------------------------------------------------------------

//! The sync's states, with the clock passed in: a change of the synced fields is sent 3 s after
//! the last one; the account's are fetched at start-up and when the window comes back after 5
//! minutes; a failure is retried after 1, 5, then every 30 minutes. What lasts between runs (the
//! switch, the revision, the last synced document and this computer's preferences before the
//! account's were applied) is in the settings, which each step is given.

mod answers;
mod choices;
mod hold;
mod jobs;
mod timing;

pub use hold::Window;
pub use jobs::{SyncAnswer, SyncJob, SyncNotice, SyncStatus};

use super::{
    apply::apply_quietly,
    document::{System, compose, from_settings},
};
use crate::error::AccountError;
use orin_settings::WorkspaceSettings;
use serde_json::Value;
use std::time::{Duration, Instant};

/// How long a change waits for the next one before it is sent.
pub const QUIET: Duration = Duration::from_secs(3);
/// How often regaining the window fetches the account's preferences, at most.
pub const REFETCH: Duration = Duration::from_secs(5 * 60);
/// The waits before each retry of a failed request; the last repeats.
const RETRIES: [Duration; 3] = [
    Duration::from_secs(60),
    Duration::from_secs(5 * 60),
    Duration::from_secs(30 * 60),
];

/// What a request was, for its retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    Fetch,
    Save,
}

/// A save on its way: the document, and the fields it was made from.
#[derive(Clone, Debug)]
struct Sent {
    document: Value,
    fields: Value,
}

/// The sync of one window.
#[derive(Clone, Debug)]
pub struct Syncer {
    system: System,
    status: SyncStatus,
    /// The synced fields when they were last synced, to tell the user's changes from the rest.
    before: Value,
    /// A layout the account chose, waiting while the window can't switch.
    held_layout: Option<Value>,
    /// The window can't switch its layout now.
    layout_busy: bool,
    /// The synced fields as last seen, to notice a change.
    seen: Value,
    /// A change waits to be sent then.
    due: Option<Instant>,
    /// What is on its way: a fetch, or the document being saved.
    in_flight: Option<(Asked, Option<Sent>)>,
    retry: Option<(Asked, Instant)>,
    attempts: usize,
    fetched_at: Option<Instant>,
    synced_at: Option<Instant>,
}

impl Syncer {
    /// The sync as the settings left it. What was last synced is read from the kept document, so
    /// a change not sent before the last quit is still this computer's to send.
    pub fn new(settings: &WorkspaceSettings, system: System) -> Self {
        let fields = from_settings(settings, system);
        let before = settings.account.base.as_ref().map_or_else(
            || fields.clone(),
            |base| {
                let mut synced = settings.clone();
                apply_quietly(base, &mut synced, system);
                from_settings(&synced, system)
            },
        );
        let status = if settings.account.sync {
            SyncStatus::NotYet
        } else {
            SyncStatus::Off
        };
        Self {
            system,
            status,
            before,
            held_layout: None,
            layout_busy: false,
            seen: fields,
            due: None,
            in_flight: None,
            retry: None,
            attempts: 0,
            fetched_at: None,
            synced_at: None,
        }
    }

    pub fn status(&self) -> &SyncStatus {
        &self.status
    }

    pub fn synced_at(&self) -> Option<Instant> {
        self.synced_at
    }

    pub fn notice(&self, settings: &WorkspaceSettings) -> Option<SyncNotice> {
        settings
            .account
            .before_sync
            .is_some()
            .then_some(SyncNotice::Applied)
    }

    /// When a timer should next call [`Syncer::tick`]: a change to send or a retry.
    pub fn next_wake(&self) -> Option<Instant> {
        let retry = self.retry.map(|(_, at)| at);
        [self.due, retry].into_iter().flatten().min()
    }

    fn running(&self, settings: &WorkspaceSettings) -> bool {
        settings.account.sync && self.status != SyncStatus::Paused
    }

    /// Start-up, a sign-in, or the switch turned on: fetch the account's preferences.
    pub fn start(&mut self, settings: &WorkspaceSettings, now: Instant) -> Option<SyncJob> {
        if !self.running(settings) || self.in_flight.is_some() {
            return None;
        }
        self.fetch(now)
    }

    pub(super) fn fetch(&mut self, now: Instant) -> Option<SyncJob> {
        self.in_flight = Some((Asked::Fetch, None));
        self.fetched_at = Some(now);
        self.status = SyncStatus::Busy;
        Some(SyncJob::Fetch)
    }

    /// Send this computer's document over the last synced one.
    fn save(&mut self, settings: &WorkspaceSettings) -> Option<SyncJob> {
        let now = from_settings(settings, self.system);
        let document = compose(settings.account.base.as_ref(), &now, &self.before);
        self.send(settings.account.revision.unwrap_or(0), document, now)
    }

    fn send(&mut self, revision: u64, document: Value, fields: Value) -> Option<SyncJob> {
        self.due = None;
        if document.to_string().len() > super::MAX_DOCUMENT {
            tracing::warn!(target: "orin::account", "The preferences are too large to sync");
            self.status = SyncStatus::Failed(AccountError::Service(crate::Code::TooLarge));
            return None;
        }
        let sent = Sent {
            document: document.clone(),
            fields,
        };
        self.in_flight = Some((Asked::Save, Some(sent)));
        self.status = SyncStatus::Busy;
        Some(SyncJob::Save { revision, document })
    }
}

#[cfg(test)]
mod tests;
