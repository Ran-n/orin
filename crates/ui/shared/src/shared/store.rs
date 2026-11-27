// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:58:11.457036
//+ Revised: 	2026/11/27 00:32:27.302229
// -----------------------------------------------------------------------------

//! What the shared state does itself: start work on the pool, save edited settings soon, and
//! show or clear the error banner.

use super::Shared;
use gpui::Context;
use orin_process::own_thread;
use orin_settings::{Page, WorkspaceSettings};
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

const CLOSING: &str = "The workspace is closing.";
const NO_WORKERS: &str = "Orin's background workers aren't running. Close Orin and start it again.";
/// The thread that drops a spare folder watcher when no worker takes it.
pub const WATCH_DROP_THREAD: &str = "orin-watch-drop";

/// How many displaced messages are kept: the banner is one slot, so few wait at once.
pub(super) const MAX_DISPLACED: usize = 8;

impl Shared {
    pub fn new(settings: WorkspaceSettings, error: Option<String>) -> Self {
        Self {
            settings,
            error,
            closing: false,
            dirty: None,
            workers: None,
            folder_open: false,
            review_tab_picked: false,
            displaced: Vec::new(),
        }
    }

    /// The page the window goes back to: none (the regions), or Welcome while no folder is open.
    pub fn home(&self) -> Option<Page> {
        (!self.folder_open).then_some(Page::Welcome)
    }

    /// Run `job` on the worker pool, or say why not, without showing it: for a caller that has
    /// another way to run it.
    pub fn try_submit(&self, job: impl FnOnce() + Send + 'static) -> Result<(), &'static str> {
        // No workers means either shutdown took them or they never started.
        let missing = if self.closing { CLOSING } else { NO_WORKERS };
        self.workers
            .as_ref()
            .ok_or(missing)
            .and_then(|workers| workers.submit(job))
    }

    /// Run `work` on a worker, or on a thread named `thread` when no worker takes it; here only
    /// when no thread can be started.
    pub fn run_off_the_ui_thread(&self, thread: &str, work: impl FnOnce() + Send + 'static) {
        // Whoever gets to it first runs it: the worker, or the thread a refusal starts.
        let work = Arc::new(Mutex::new(Some(Box::new(work) as own_thread::Work)));
        let queued = work.clone();
        let Err(message) = self.try_submit(move || own_thread::run_once(&queued)) else {
            return;
        };
        tracing::info!(target: "orin::project", message, thread, "no worker took the work; it gets a thread of its own");
        own_thread::run_on_own_thread(thread, move || own_thread::run_once(&work));
    }

    /// Run `job` on the worker pool; when it can't, say why in the error banner.
    pub fn submit(&mut self, job: impl FnOnce() + Send + 'static, cx: &mut Context<Self>) -> bool {
        if let Err(message) = self.try_submit(job) {
            tracing::warn!(target: "orin::desktop", message, "Background job refused");
            self.fail(message, cx);
            return false;
        }
        true
    }

    /// Change the settings and mark them for saving.
    pub fn edit<R>(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut WorkspaceSettings) -> R,
    ) -> R {
        if self.closing {
            // The final save took its copy as the quit began: a change now would show, and be
            // lost. It is made on a copy and dropped.
            tracing::debug!(target: "orin::settings", "a settings change while closing is dropped");
            return edit(&mut self.settings.clone());
        }
        let result = edit(&mut self.settings);
        self.mark_changed(cx);
        result
    }

    /// The settings changed in place; save them soon.
    pub fn mark_changed(&mut self, cx: &mut Context<Self>) {
        self.dirty = Some(Instant::now());
        cx.notify();
    }

    /// Show `message` in the error banner.
    pub fn fail(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.show(message.into());
        cx.notify();
    }

    /// Put `message` in the banner, keeping what it replaces for whoever said that.
    pub fn show(&mut self, message: String) {
        self.displaced.retain(|kept| *kept != message);
        if let Some(shown) = self.error.take().filter(|shown| *shown != message) {
            if self.displaced.len() == MAX_DISPLACED {
                self.displaced.remove(0);
            }
            self.displaced.push(shown);
        }
        self.error = Some(message);
    }

    /// Whether `message` lost the banner to a newer one since it was last shown; asked once.
    pub fn take_displaced(&mut self, message: &str) -> bool {
        let kept = self.displaced.len();
        self.displaced.retain(|said| said != message);
        self.displaced.len() != kept
    }

    pub fn clear_error(&mut self, cx: &mut Context<Self>) {
        if self.error.take().is_some() {
            cx.notify();
        }
    }
}
