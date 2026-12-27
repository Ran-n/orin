/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/24 04:32:49.495493
+ Revised: 	2026/12/27 05:07:09.262086
*/

//! How settings are written: each write is numbered when it is asked for, and the store never
//! lets an older one replace a newer one. The write runs on a worker and reports to the window.

use crate::events::{Event, EventSender, SettingsRefused};
use crate::texts::saving as texts;
use orin_process::outcome;
use orin_settings::{SettingsStore, WorkspaceSettings};

use super::notices;

/// Where settings are written, in the order their writes were asked for.
#[derive(Clone)]
pub struct SettingsWriter {
    store: SettingsStore,
}

impl SettingsWriter {
    pub fn new(store: SettingsStore) -> Self {
        Self { store }
    }

    /// Write `settings` as number `generation`, unless a newer one has been written: that one holds
    /// the settings.
    pub fn write(
        &self,
        generation: u64,
        settings: &WorkspaceSettings,
    ) -> Result<(), SettingsRefused> {
        let written = self.store.save_as(generation, settings).map_err(|error| {
            tracing::error!(%error, "Settings save failed");
            SettingsRefused {
                said: notices::not_saved(&error, self.store.path()),
                from_newer: error.from_newer(),
            }
        })?;
        if !written {
            tracing::debug!(generation, "Settings save overtaken by a newer one");
        }
        Ok(())
    }
}

/// Reading or writing the file panicked, which says nothing about who wrote it.
pub(super) fn panicked(said: &str) -> SettingsRefused {
    SettingsRefused {
        said: said.to_owned(),
        from_newer: false,
    }
}

/// Writes the settings on a worker and hands the outcome back to the window.
pub fn send_save(
    writer: &SettingsWriter,
    generation: u64,
    settings: &WorkspaceSettings,
    sender: &EventSender,
) {
    // The next save waits for this answer, so a panic is one too.
    let saved = outcome("settings save", || writer.write(generation, settings))
        .unwrap_or_else(|_| Err(panicked(texts::save_panicked())));
    if sender.send(Event::Saved(saved)).is_err() {
        tracing::debug!("Workspace closed before settings acknowledgement");
    }
}
