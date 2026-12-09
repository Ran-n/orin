// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:34.561572
//+ Revised: 	2026/11/30 03:59:34.561572
// -----------------------------------------------------------------------------

//! The sync's requests, as the worker runs them, and what each comes to.

use crate::{error::AccountError, preferences::Stored};
use serde_json::Value;

/// One request of the sync.
#[derive(Clone, Debug, PartialEq)]
pub enum SyncJob {
    /// `GET /v1/preferences`.
    Fetch,
    /// `PUT /v1/preferences` over `revision`.
    Save { revision: u64, document: Value },
    /// `DELETE /v1/preferences`: "Delete synced preferences".
    Delete,
}

impl SyncJob {
    /// Its name in the log and the test driver.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Fetch => "fetch_preferences",
            Self::Save { .. } => "save_preferences",
            Self::Delete => "delete_preferences",
        }
    }
}

/// What a sync request came to.
#[derive(Clone, Debug, PartialEq)]
pub enum SyncAnswer {
    Fetched(Stored),
    /// Saved as this revision.
    Saved(u64),
    /// Another computer saved first: what it saved, to merge with.
    Conflict(Stored),
    Deleted,
    NoToken,
    Failed(AccountError),
}

/// Where the sync is, as the card says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyncStatus {
    /// The switch is off on this computer.
    Off,
    /// Nothing synced yet this run.
    NotYet,
    Busy,
    Synced,
    /// The service can't be reached; it is tried again later.
    Offline,
    Failed(AccountError),
    /// The account's document is a newer Orin's.
    Paused,
}

impl SyncStatus {
    /// Its name in the test driver.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::NotYet => "not_yet",
            Self::Busy => "busy",
            Self::Synced => "synced",
            Self::Offline => "offline",
            Self::Failed(_) => "failed",
            Self::Paused => "paused",
        }
    }
}

/// What the card tells the user besides the status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncNotice {
    /// The account's preferences replaced this computer's, which "Keep this computer's instead"
    /// puts back.
    Applied,
}
