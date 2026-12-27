/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:46.737455
+ Revised: 	2026/12/27 05:07:08.742941
*/

//! Remembering the workspace: saving settings when they change, and recovering when that fails.

mod merge;
mod notices;
mod retry;
mod writer;

use super::Workspace;
use crate::agent_list::AccountsSection;
use crate::events::{Event, EventSender, SettingsRefused};
use crate::placement::{self, Placement, Shown};
use crate::project_model::Saving;
use crate::sentence::Sentence;
use crate::shared::{Refusal, SharedAccess};
use crate::texts::saving as texts;
use crate::update_actions::UpdateBar;
use gpui::{Context, Window};
use merge::session_over_stored;
pub use notices::unread_at_start;
use orin_process::outcome;
use orin_settings::{SettingsStore, WorkspaceSettings};
pub use retry::SaveRetry;
use std::time::{Duration, Instant};
pub use writer::SettingsWriter;
use writer::{panicked, send_save};

/// Changes are saved once they have been quiet this long, so a drag is one write.
pub(super) const SAVE_DELAY: Duration = Duration::from_millis(350);

/// The settings saves asked for: whether one runs, its retries, and which is the newest.
#[derive(Default)]
pub struct SettingsSaves {
    /// A settings save is running on a worker.
    pub state: Saving,
    /// The retries of a settings save the workers refused.
    pub retry: SaveRetry,
    /// The number of the last settings save asked for: a later one is newer.
    pub generation: u64,
}

/// Whether the settings file is being saved, and what Retry saving does while it isn't.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsFile {
    /// Changes are written as usual.
    Saving,
    /// The last write failed: Retry writes this session's settings again.
    SaveFailed,
    /// The file couldn't be read at start: Retry reads it first, instead of writing over what
    /// the user may have repaired.
    Unread,
}

impl SettingsFile {
    /// Whether changes may be written to the file now.
    pub fn writable(self) -> bool {
        self == Self::Saving
    }

    /// Whether the last save at closing may be tried: a failed write may work now, while a file
    /// that couldn't be read must not be written over.
    pub fn final_save(self) -> bool {
        self != Self::Unread
    }
}

/// Read the settings file again; a failure says what to repair.
fn reread(store: &SettingsStore) -> Result<WorkspaceSettings, SettingsRefused> {
    store.load().map_err(|error| {
        tracing::warn!(target: "orin::settings", %error, "Settings file still unreadable");
        SettingsRefused {
            said: notices::still_unread(&error, store.path()),
            from_newer: error.from_newer(),
        }
    })
}

impl Workspace {
    /// Retry saving. After a failed write the session's settings are written again; after a
    /// file that couldn't be read at start, the file is read first, and a repaired one keeps
    /// its preferences, with only this session's window and project state laid over it.
    pub fn retry_saving(&mut self, cx: &mut Context<Self>) {
        self.clear_error(cx);
        if self.settings_file != SettingsFile::Unread {
            self.settings_file = SettingsFile::Saving;
            self.changed(cx);
            return;
        }
        let store = self.store.clone();
        let sender = self.sender.clone();
        self.submit(move || send_reread(&store, &sender), cx);
        cx.notify();
    }

    pub fn settings_reread(
        &mut self,
        result: Result<WorkspaceSettings, SettingsRefused>,
        cx: &mut Context<Self>,
    ) {
        // The final save has its copy of the settings: one read now would show and be lost.
        if self.closing(cx) {
            return;
        }
        let stored = match result {
            Ok(stored) => stored,
            Err(refused) => {
                self.settings_refused(refused, cx);
                cx.notify();
                return;
            }
        };
        tracing::info!(target: "orin::settings", "Repaired settings file read; saving resumes");
        let merged = session_over_stored(stored, self.settings(cx));
        // The repaired file's shortcuts are bound now, not at the next start.
        crate::keymap::apply(&merged.keymap, cx);
        // And its language is spoken in every window.
        if let Some(language) = merged.language {
            orin_i18n::set_current(language);
            cx.refresh_windows();
        }
        self.shared.as_mut(cx).settings = merged;
        // As are its tool folders searched.
        self.accounts.update(cx, AccountsSection::refresh_tools);
        self.settings_file = SettingsFile::Saving;
        self.changed(cx);
    }

    /// Show why the settings file couldn't be read or written. One a newer Orin wrote needs that Orin.
    pub(crate) fn settings_refused(&mut self, refused: SettingsRefused, cx: &mut Context<Self>) {
        self.fail(refused.said, cx);
        if refused.from_newer {
            self.update_bar.update(cx, UpdateBar::newer_data_met);
        }
    }

    /// Remember the window's size and place as the user changes them.
    pub(super) fn observe_bounds(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.closing(cx) {
            return;
        }
        let before = Placement::of(self.settings(cx));
        let shown = Shown {
            bounds: window.window_bounds(),
            visibility: placement::visibility(window),
            scale: window.scale_factor(),
        };
        let now = before.after(shown);
        if now != before {
            self.edit_settings(cx, |settings| now.store(settings));
        }
    }

    /// Marks the settings as changed now; the tick saves them once they have been quiet.
    pub fn changed(&mut self, cx: &mut Context<Self>) {
        self.shared.as_mut(cx).dirty = Some(Instant::now());
        cx.notify();
    }

    pub(super) fn save_if_ready(&mut self, cx: &mut Context<Self>) {
        let dirty = self.shared.read(cx).dirty;
        let settled = dirty.is_some_and(|time| time.elapsed() >= SAVE_DELAY);
        let busy = self.settings_saves.state == Saving::InFlight;
        let waiting = self.settings_saves.retry.waiting(Instant::now());
        if self.closing(cx) || !self.settings_file.writable() || busy || !settled || waiting {
            return;
        }
        let generation = self.next_settings_generation();
        let (settings, writer) = (self.settings(cx).clone(), self.settings_writer());
        let sender = self.sender.clone();
        let job = move || send_save(&writer, generation, &settings, &sender);
        let taken = self.shared.read(cx).try_submit(job);
        match taken {
            Ok(()) => {
                self.settings_saves.state = Saving::InFlight;
                self.shared.as_mut(cx).dirty = None;
                self.settings_saves.retry.accepted();
            }
            Err(refusal) => self.refused_for_now(refusal, cx),
        }
    }

    /// Where settings are written from now on; its clones share the order of the writes.
    pub(crate) fn settings_writer(&self) -> SettingsWriter {
        SettingsWriter::new(self.store.clone())
    }

    /// The number of the next settings save: each one is newer than the save before it.
    pub(crate) fn next_settings_generation(&mut self) -> u64 {
        self.settings_saves.generation += 1;
        self.settings_saves.generation
    }

    /// The queue refused the save: it is kept, tried again after a short wait, and named in the
    /// banner only once the refusal has lasted.
    fn refused_for_now(&mut self, refusal: Refusal, cx: &mut Context<Self>) {
        let now = Instant::now();
        let notice = match refusal {
            Refusal::NoWorkers => Sentence(texts::no_workers),
            Refusal::Busy | Refusal::Closing => refusal.sentence(),
        };
        self.settings_saves.retry.refused(now);
        if self.settings_saves.retry.notice_due(now)
            && self.settings_saves.retry.show_notice(notice)
        {
            tracing::warn!(target: "orin::desktop", %refusal, "Settings save still waiting for the workers");
            self.fail(notice, cx);
        }
    }

    /// A save reached the file: a busy notice this save was waiting under is no longer true.
    pub(crate) fn settings_written(&mut self, cx: &mut Context<Self>) {
        if let Some(notice) = self.settings_saves.retry.written() {
            self.clear_error_saying(notice, cx);
        }
    }
}

/// Reads the settings file on a worker and hands the result back to the window.
fn send_reread(store: &SettingsStore, sender: &EventSender) {
    let result = outcome("settings read", || reread(store))
        .unwrap_or_else(|_| Err(panicked(texts::read_panicked())));
    if sender
        .send(Event::SettingsReread(Box::new(result)))
        .is_err()
    {
        tracing::debug!("Workspace closed before the settings were read again");
    }
}

#[cfg(test)]
mod tests {
    use super::SettingsFile;

    #[test]
    fn unit_only_a_file_that_could_not_be_read_is_left_alone_at_closing() {
        assert!(SettingsFile::Saving.final_save());
        assert!(SettingsFile::SaveFailed.final_save(), "it may work now");
        assert!(!SettingsFile::Unread.final_save());
    }
}
