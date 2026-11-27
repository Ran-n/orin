// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:29.483815
//+ Revised: 	2026/11/27 00:32:27.382239
// -----------------------------------------------------------------------------

//! State every part of the window reads and changes: the remembered settings, the error banner,
//! and whether the window is closing.
//!
//! It is one GPUI entity, handed to each component when it is built, so components never reach
//! into the window shell for it. Editing the settings here only marks them changed; the shell
//! observes the mark and saves once the edits have been quiet for a moment.

use gpui::{App, Context, Entity};
use orin_process::background::Workers;
use orin_project::ProjectError;
use orin_settings::{Appearance, RegionId, ReviewTab, WorkspaceSettings};
use std::time::Instant;

pub struct Shared {
    pub settings: WorkspaceSettings,
    /// The message in the error banner, if any.
    pub error: Option<String>,
    /// The window is shutting down: nothing new may start.
    pub closing: bool,
    /// When the settings last changed without being saved yet.
    pub dirty: Option<Instant>,
    /// The bounded pool every component runs its file and process work on; shutdown takes it.
    pub workers: Option<Workers>,
    /// A folder is open, so the regions have something to show.
    pub folder_open: bool,
    /// A review tab was picked by hand this run (a click, a shortcut, an opened file), so
    /// Changes no longer opens by itself.
    pub review_tab_picked: bool,
    /// Messages a newer one took the banner from, oldest first, for whoever said them to say them
    /// again. The banner's x keeps none: what it showed was read.
    pub displaced: Vec<String>,
}

/// What a component holding the [`Shared`] entity can do with it. Each component implements
/// `shared`; the rest comes with the trait, so every part of the window reads and changes the
/// shared state the same way.
pub trait SharedAccess: Sized + 'static {
    fn shared(&self) -> &Entity<Shared>;

    fn settings<'a>(&self, cx: &'a App) -> &'a WorkspaceSettings {
        &self.shared().read(cx).settings
    }

    /// Change the settings and save them soon.
    fn edit_settings<R>(&self, cx: &mut App, edit: impl FnOnce(&mut WorkspaceSettings) -> R) -> R {
        self.shared().update(cx, |shared, cx| shared.edit(cx, edit))
    }

    fn closing(&self, cx: &App) -> bool {
        self.shared().read(cx).closing
    }

    fn error<'a>(&self, cx: &'a App) -> Option<&'a str> {
        self.shared().read(cx).error.as_deref()
    }

    /// Show `message` in the error banner.
    fn fail(&self, message: impl Into<String>, cx: &mut App) {
        let message = message.into();
        self.shared()
            .update(cx, |shared, cx| shared.fail(message, cx));
    }

    /// Whether `message` lost the banner to a newer one since it was last shown; asked once.
    fn take_displaced(&self, message: &str, cx: &mut App) -> bool {
        self.shared()
            .update(cx, |shared, _| shared.take_displaced(message))
    }

    fn clear_error(&self, cx: &mut App) {
        self.shared()
            .update(cx, |shared, cx| shared.clear_error(cx));
    }

    /// Say in the banner that work couldn't start now, unless the banner already says something:
    /// a warning showing matters more. The caller takes `message` back when the work starts.
    fn say_refused(&self, message: &'static str, cx: &mut App) {
        if self.error(cx).is_none() {
            self.fail(message, cx);
        }
    }

    /// Take `message` off the error banner, if that is what it shows.
    fn clear_error_saying(&self, message: &str, cx: &mut App) {
        if self.error(cx) == Some(message) {
            self.clear_error(cx);
        }
    }

    /// Put the open page away: the regions come back, or Welcome while there is no folder for
    /// them to show.
    fn close_page(&self, cx: &mut App) {
        let home = self.shared().read(cx).home();
        self.edit_settings(cx, |settings| settings.page = home);
    }

    /// Run `job` on the shared worker pool; a refusal is shown in the error banner.
    fn submit(&self, job: impl FnOnce() + Send + 'static, cx: &mut App) -> bool {
        self.shared()
            .update(cx, |shared, cx| shared.submit(job, cx))
    }

    /// Run `work` on a worker, or on a thread named `thread` when no worker takes it; here only
    /// when no thread can be started. A refusal is no news for the banner: the work still runs.
    fn run_off_the_ui_thread(&self, thread: &str, work: impl FnOnce() + Send + 'static, cx: &App) {
        self.shared().read(cx).run_off_the_ui_thread(thread, work);
    }

    /// Run `job` on the shared worker pool; a refusal is only logged, for a caller that then runs
    /// it another way.
    fn try_submit(&self, job: impl FnOnce() + Send + 'static, cx: &App) -> bool {
        let refused = self.shared().read(cx).try_submit(job);
        if let Err(message) = refused {
            tracing::debug!(target: "orin::desktop", message, "background job refused; run another way");
        }
        refused.is_ok()
    }

    /// Say in the error banner what `error` means for the person using Orin.
    fn show_project_error(&self, error: &ProjectError, cx: &mut App) {
        tracing::warn!(%error, "Project operation could not complete");
        self.fail(crate::project_errors::project_error_message(error), cx);
    }

    /// Say in the error banner why a file could not be saved.
    fn show_save_error(&self, error: &ProjectError, cx: &mut App) {
        tracing::warn!(%error, "File could not be saved");
        self.fail(crate::project_errors::save_error_message(error), cx);
    }

    /// Bring the region `id` back if it was hidden (the terminal opens); the caller saves.
    fn show_region(&self, id: RegionId, cx: &mut App) {
        self.edit_settings(cx, |settings| {
            let layout = &mut settings.layout;
            match id {
                RegionId::Conversation => {
                    if let Some(pane) = layout.review_pane_mut() {
                        pane.review_wide = false;
                    }
                }
                RegionId::Terminal => layout.terminal_open = true,
                _ => {
                    let arrangement = layout.arrangement_mut();
                    if let Some(region) = arrangement.region_mut(id) {
                        region.visible = true;
                        arrangement.prefer(Some(id));
                    }
                }
            }
        });
    }

    /// Show the review region on `tab`, picked by hand; the caller saves the change.
    fn show_review_tab(&self, tab: ReviewTab, cx: &mut App) {
        self.show_region(RegionId::Review, cx);
        self.shared()
            .update(cx, |shared, _| shared.review_tab_picked = true);
        self.edit_settings(cx, |settings| {
            if let Some(pane) = settings.layout.review_pane_mut() {
                pane.review_tab = tab;
            }
        });
    }

    /// Larger (`steps` > 0) or smaller text, within the allowed sizes.
    fn step_text_size(&self, steps: f32, cx: &mut App) {
        self.change_settings(cx, |settings| settings.appearance.step_text_size(steps));
    }

    fn default_text_size(&self, cx: &mut App) {
        self.change_settings(cx, |settings| {
            settings.appearance.text_size = Appearance::DEFAULT_TEXT_SIZE
        });
    }

    /// The chosen layout's regions back in their first order, at their default widths and with
    /// its default options, and the terminal closed at its first height, which every layout
    /// shares; other layouts keep their regions.
    fn reset_layout(&self, cx: &mut App) {
        self.change_settings(cx, |settings| {
            settings.layout.reset_current();
            settings.layout.terminal_open = false;
        });
    }

    /// Apply `edit`, and mark the settings for saving only if it changed them.
    fn change_settings(&self, cx: &mut App, edit: impl FnOnce(&mut WorkspaceSettings)) {
        self.shared().update(cx, |shared, cx| {
            if shared.closing {
                // The final save has its copy already; see `Shared::edit`.
                tracing::debug!(target: "orin::settings", "a settings change while closing is dropped");
                return;
            }
            let before = shared.settings.clone();
            edit(&mut shared.settings);
            if shared.settings != before {
                shared.mark_changed(cx);
            }
        });
    }

    /// The settings changed in place: save them soon, and redraw this component.
    fn changed(&self, cx: &mut Context<Self>) {
        self.shared()
            .update(cx, |shared, cx| shared.mark_changed(cx));
        cx.notify();
    }
}

mod store;

pub use store::WATCH_DROP_THREAD;
#[cfg(test)]
mod tests;
