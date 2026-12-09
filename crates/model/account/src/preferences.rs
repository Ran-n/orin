/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 03:59:35.033580
+ Revised: 	2026/12/02 16:35:23.275682
*/

//! The preferences that follow the account to every computer: one JSON document (schema 1) taken
//! from and applied to [`WorkspaceSettings`], the three-way merge of two computers' changes, and
//! the sync's states. Only the fields in [`fields::SYNCED`] are ever in the document; paths,
//! projects, window places and fonts never leave the computer.
//!
//! The merge works on JSON values, so a field a newer Orin added is carried along untouched.

#[cfg(test)]
mod agent_chat_tests;
pub mod apply;
pub mod document;
pub mod fields;
pub mod merge;
pub mod sync;
#[cfg(test)]
mod tests;

pub use apply::{Applied, apply, apply_quietly};
pub use document::{SCHEMA, System, compose, from_settings, schema_of};
pub use merge::merge;
pub use sync::{QUIET, REFETCH, SyncAnswer, SyncJob, SyncNotice, SyncStatus, Syncer, Window};

use serde_json::Value;

/// The account's preferences as the service keeps them: a revision, and the document, which is
/// `None` before any computer saved one.
#[derive(Clone, Debug, PartialEq)]
pub struct Stored {
    pub revision: u64,
    pub document: Option<Value>,
}

/// The largest document kept, as the service's limit for it and the settings' for the base.
pub const MAX_DOCUMENT: usize = orin_settings::MAX_SYNCED_DOCUMENT;
