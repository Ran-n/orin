// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:47:46.984249
//+ Revised: 	2026/11/24 07:47:59.665358
// -----------------------------------------------------------------------------

//! A save in two steps: its settings are written to a temporary file (staging), and then it
//! replaces the settings file only if no newer save has been committed (commit).

use std::sync::{Mutex, MutexGuard, PoisonError};

use tempfile::NamedTempFile;

use super::{SettingsStore, sync_directory};
use crate::{SettingsError, WorkspaceSettings};

/// Settings written to a temporary file, waiting to replace the settings file in
/// [`StagedSave::commit`].
#[derive(Debug)]
pub struct StagedSave {
    pub(super) store: SettingsStore,
    pub(super) settings: WorkspaceSettings,
    pub(super) temporary: NamedTempFile,
}

impl StagedSave {
    /// Replace the settings file with these settings, unless a newer generation was committed
    /// (then `Ok(false)`, and the temporary file is removed). `None` commits as the newest write,
    /// which is what a plain save does. Settings the file already holds are committed without
    /// replacing it, so a later stale write can't undo them.
    pub fn commit(self, generation: Option<u64>) -> Result<bool, SettingsError> {
        let Self {
            store,
            settings,
            temporary,
        } = self;
        let mut committed = lock_committed(&store.committed);
        let generation = match generation {
            Some(generation) if generation < *committed => return Ok(false),
            Some(generation) => generation,
            None => committed.saturating_add(1),
        };
        if !store.holds_identical(&settings)? {
            store.replace_with(temporary)?;
            // The settings are in place from here on: nothing after it may report a failed save,
            // or let an older one replace them.
            *committed = generation;
            if let Err(error) = sync_directory(store.parent_directory()) {
                tracing::warn!(target: "orin::settings", %error, "the settings folder could not be flushed to disk");
            }
            tracing::debug!(target: "orin::settings", "workspace settings saved");
        }
        *committed = generation;
        Ok(true)
    }
}

/// The record of committed generations. Its lock is held only for the check and the replacement,
/// never while settings are staged, and a panic while it is held doesn't stop later saves.
fn lock_committed(committed: &Mutex<u64>) -> MutexGuard<'_, u64> {
    committed.lock().unwrap_or_else(PoisonError::into_inner)
}
