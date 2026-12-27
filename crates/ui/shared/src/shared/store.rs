/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:58:11.457036
+ Revised: 	2026/12/27 03:40:27.452735
*/

//! The shared state, and what it does itself: start work on the pool, save edited settings soon,
//! and show or clear the error banner.

use super::Refusal;
use crate::sentence::Said;
use gpui::Context;
use orin_process::{background::Workers, own_thread};
use orin_settings::{Page, WorkspaceSettings};
use std::{
    panic::Location,
    sync::{Arc, Mutex},
    time::Instant,
};

/// The thread that drops a spare folder watcher when no worker takes it.
pub const WATCH_DROP_THREAD: &str = "orin-watch-drop";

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
    /// A permission request or an unsaved edit is on screen, so a layout chosen on another
    /// computer waits; the window sets it as it draws.
    pub layout_window: orin_account::preferences::Window,
}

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
            layout_window: orin_account::preferences::Window::Free,
        }
    }

    /// The page the window goes back to: none (the regions), or Welcome while no folder is open.
    pub fn home(&self) -> Option<Page> {
        (!self.folder_open).then_some(Page::Welcome)
    }

    /// Run `job` on the worker pool, or say why not, without showing it: for a caller that has
    /// another way to run it.
    #[track_caller]
    pub fn try_submit(&self, job: impl FnOnce() + Send + 'static) -> Result<(), Refusal> {
        self.try_submit_from(Location::caller(), job)
    }

    /// [`Shared::try_submit`], for a job asked for at `asked_at`.
    fn try_submit_from(
        &self,
        asked_at: &'static Location<'static>,
        job: impl FnOnce() + Send + 'static,
    ) -> Result<(), Refusal> {
        // No workers means either shutdown took them or they never started.
        let missing = if self.closing {
            Refusal::Closing
        } else {
            Refusal::NoWorkers
        };
        let workers = self.workers.as_ref().ok_or(missing)?;
        // A pool still here takes work until its queue is full.
        let queued = workers.submit_from(asked_at, job);
        queued.map_err(|_| Refusal::Busy)
    }

    /// Run `work` on a worker, or on a thread named `thread` when no worker takes it; here only
    /// when no thread can be started.
    #[track_caller]
    pub fn run_off_the_ui_thread(&self, thread: &str, work: impl FnOnce() + Send + 'static) {
        // Whoever gets to it first runs it: the worker, or the thread a refusal starts.
        let work = Arc::new(Mutex::new(Some(Box::new(work) as own_thread::Work)));
        let queued = work.clone();
        let queued = move || own_thread::run_once(&queued);
        let Err(refusal) = self.try_submit_from(Location::caller(), queued) else {
            return;
        };
        tracing::info!(target: "orin::project", %refusal, thread, "no worker took the work; it gets a thread of its own");
        own_thread::run_on_own_thread(thread, move || own_thread::run_once(&work));
    }

    /// Run `job` on the worker pool; when it can't, say why in the error banner.
    #[track_caller]
    pub fn submit(&mut self, job: impl FnOnce() + Send + 'static, cx: &mut Context<Self>) -> bool {
        self.submit_from(Location::caller(), job, cx)
    }

    /// [`Shared::submit`], for a job asked for at `asked_at`.
    pub(super) fn submit_from(
        &mut self,
        asked_at: &'static Location<'static>,
        job: impl FnOnce() + Send + 'static,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Err(refusal) = self.try_submit_from(asked_at, job) {
            tracing::warn!(target: "orin::desktop", %refusal, "Background job refused");
            self.fail(refusal.sentence(), cx);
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
    pub fn take_displaced(&mut self, message: impl Said) -> bool {
        let kept = self.displaced.len();
        self.displaced.retain(|said| !message.is(said));
        self.displaced.len() != kept
    }

    pub fn clear_error(&mut self, cx: &mut Context<Self>) {
        if self.error.take().is_some() {
            cx.notify();
        }
    }
}
