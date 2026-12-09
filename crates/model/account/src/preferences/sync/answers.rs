// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:34.344780
//+ Revised: 	2026/11/30 03:59:34.344780
// -----------------------------------------------------------------------------

//! What each answer does: the account's document applied (on the first sync, in place of this
//! computer's, which are kept for "Keep this computer's instead"; after that, merged with this
//! computer's changes), a conflict merged and sent again, and failures retried.

use super::{Asked, RETRIES, SyncAnswer, SyncJob, SyncStatus, Syncer};
use crate::{
    error::AccountError,
    preferences::{Stored, apply, compose, document::SCHEMA, from_settings, merge, schema_of},
};
use orin_settings::WorkspaceSettings;
use serde_json::Value;
use std::time::Instant;

/// What a merge is between: the last synced document, and the account's at `revision`.
struct Sides<'a> {
    base: &'a Value,
    remote: &'a Value,
    revision: u64,
}

impl Syncer {
    /// The answer to the request on its way; the next request, if one is needed.
    pub fn answered(
        &mut self,
        answer: SyncAnswer,
        settings: &mut WorkspaceSettings,
        now: Instant,
    ) -> Option<SyncJob> {
        let (asked, sent) = self.in_flight.take()?;
        match answer {
            SyncAnswer::Fetched(stored) | SyncAnswer::Conflict(stored) => {
                self.attempts = 0;
                self.received(&stored, settings, now)
            }
            SyncAnswer::Saved(revision) => {
                self.attempts = 0;
                settings.account.revision = Some(revision);
                if let Some(sent) = sent {
                    settings.account.base = Some(sent.document);
                    self.before = sent.fields;
                }
                self.synced(now);
                None
            }
            SyncAnswer::Deleted => {
                self.status = SyncStatus::Off;
                None
            }
            SyncAnswer::NoToken => {
                self.status = SyncStatus::NotYet;
                None
            }
            SyncAnswer::Failed(error) => self.failed(asked, error, now),
        }
    }

    /// The account's document: applied when there is one, this computer's sent when there isn't.
    fn received(
        &mut self,
        stored: &Stored,
        settings: &mut WorkspaceSettings,
        now: Instant,
    ) -> Option<SyncJob> {
        let Some(remote) = stored
            .document
            .as_ref()
            .filter(|document| document.is_object())
        else {
            // An empty account takes this computer's preferences.
            let fields = from_settings(settings, self.system);
            let document = compose(None, &fields, &fields);
            return self.send(stored.revision, document, fields);
        };
        if schema_of(remote) > SCHEMA {
            tracing::info!(target: "orin::account", "The account's preferences are a newer Orin's; sync pauses");
            self.status = SyncStatus::Paused;
            return None;
        }
        match settings.account.base.clone() {
            None => {
                self.first_sync(remote, settings);
                settings.account.revision = Some(stored.revision);
                settings.account.base = Some(remote.clone());
                self.synced(now);
                None
            }
            Some(base) => {
                let sides = Sides {
                    base: &base,
                    remote,
                    revision: stored.revision,
                };
                self.merged(sides, settings, now)
            }
        }
    }

    /// The first sync on this computer: the account's replace its preferences, which are kept.
    fn first_sync(&mut self, remote: &Value, settings: &mut WorkspaceSettings) {
        let mine = from_settings(settings, self.system);
        let was = settings.clone();
        let applied = apply(remote, settings, self.system);
        self.hold_back(&was, settings);
        tracing::info!(target: "orin::account", changed = ?applied.changed, refused = ?applied.refused, "The account's preferences were applied");
        if !applied.changed.is_empty() {
            settings.account.before_sync = Some(mine);
        }
        self.settled(settings);
    }

    /// This computer's changes and the account's, merged against the last synced document; the
    /// result is applied, and sent when the account doesn't have it yet.
    fn merged(
        &mut self,
        Sides {
            base,
            remote,
            revision,
        }: Sides<'_>,
        settings: &mut WorkspaceSettings,
        now: Instant,
    ) -> Option<SyncJob> {
        let local = compose(
            Some(base),
            &from_settings(settings, self.system),
            &self.before,
        );
        let merged = merge(base, &local, remote);
        let was = settings.clone();
        let applied = apply(&merged, settings, self.system);
        self.hold_back(&was, settings);
        if !applied.changed.is_empty() || !applied.refused.is_empty() {
            tracing::info!(target: "orin::account", changed = ?applied.changed, refused = ?applied.refused, "Synced preferences applied");
        }
        self.settled(settings);
        settings.account.revision = Some(revision);
        if merged == *remote {
            settings.account.base = Some(merged);
            self.synced(now);
            return None;
        }
        let fields = self.before.clone();
        self.send(revision, merged, fields)
    }

    /// The settings now hold what was synced: none of it is the user's change to send back.
    pub(super) fn settled(&mut self, settings: &WorkspaceSettings) {
        let fields = from_settings(settings, self.system);
        self.before = fields.clone();
        self.seen = fields;
    }

    fn synced(&mut self, now: Instant) {
        self.status = SyncStatus::Synced;
        self.synced_at = Some(now);
        self.retry = None;
    }

    /// Tried again after 1, 5, then every 30 minutes.
    fn failed(&mut self, asked: Asked, error: AccountError, now: Instant) -> Option<SyncJob> {
        let wait = RETRIES[self.attempts.min(RETRIES.len() - 1)];
        self.attempts += 1;
        self.retry = Some((asked, now + wait));
        if asked == Asked::Save {
            // The change is still to send; the retry composes it again.
            self.due = None;
        }
        tracing::warn!(target: "orin::account", code = error.code(), "A preferences request failed");
        self.status = match error {
            AccountError::Unreachable(_) => SyncStatus::Offline,
            error => SyncStatus::Failed(error),
        };
        None
    }
}
