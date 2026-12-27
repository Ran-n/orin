/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 02:28:17.347365
+ Revised: 	2026/12/27 02:22:18.640201
*/

//! The window's tick: it sleeps until a worker has news (or time-based work is due), then
//! collects finished work, polls the sessions, and saves what changed.

use super::{Workspace, saving::SAVE_DELAY};
use crate::{project_model::Saving, update_actions::UpdateBar};
use gpui::{App, Context, Window};
use orin_account::SyncStatus;
use std::time::{Duration, Instant};

/// How soon the window looks again while time-based work is due (a save, settling file changes,
/// input the shell hasn't taken).
const TICK: Duration = Duration::from_millis(80);
/// How long an idle window sleeps when no worker wakes it.
const IDLE_TICK: Duration = Duration::from_secs(1);

impl Workspace {
    /// How long to sleep before looking again unless a worker wakes the window first.
    pub(super) fn tick_interval(&self, cx: &App) -> Duration {
        // A refused save is tried again once its wait is over, not on every tick.
        if self.settings_saves.retry.waiting(Instant::now()) {
            return SAVE_DELAY;
        }
        // Nothing is due for changes that can't be saved now.
        let save_due = self.settings_file.writable() && self.shared.read(cx).dirty.is_some();
        let due = save_due
            || self.project_model.read(cx).settling()
            || self.terminal.read(cx).catching_up(cx);
        if due { TICK } else { IDLE_TICK }
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        while let Ok(event) = self.receiver.try_recv() {
            self.apply_event(event, window, cx);
        }
        if orin_ui_shared::highlight::take_ready() {
            // New colours for an editor or a code block: draw them.
            window.refresh();
        }
        let saving = if self
            .code_views()
            .iter()
            .any(|code| code.read(cx).saving(cx))
        {
            Saving::InFlight
        } else {
            Saving::Idle
        };
        self.project_model
            .update(cx, |model, cx| model.poll_watch(saving, cx));
        self.poll_sessions(cx);
        self.poll_driver(window, cx);
        self.observe_bounds(window, cx);
        self.save_if_ready(cx);
        if self.orin_account.read(cx).syncer().status() == &SyncStatus::Paused {
            self.update_bar.update(cx, UpdateBar::newer_data_met);
        }
        #[cfg(unix)]
        if orin_process::quit_signal::received() {
            self.end_session(cx);
        }
    }

    /// After the first frame, get the open file's grammar and Markdown's (every agent reply)
    /// ready on the highlight thread, so their first use draws in colour at once.
    pub(super) fn warm_grammars(&self, window: &mut Window, cx: &App) {
        let mut languages = vec!["md".to_owned()];
        let open = self.active_code(cx).read(cx).open_file(cx);
        if let Some(extension) = open.and_then(|path| path.extension()) {
            languages.push(extension.to_string_lossy().into_owned());
        }
        window.on_next_frame(move |_, _| orin_ui_shared::highlight::warm(languages));
    }

    /// Run the tick whenever a worker has news, or after its interval when none comes.
    pub(super) fn start_ticking(window: &mut Window, cx: &mut Context<Self>) {
        // A moved or resized window is remembered as soon as it happens, not at the next tick.
        cx.observe_window_bounds(window, |view, window, cx| view.observe_bounds(window, cx))
            .detach();
        let news = orin_process::wake::listen();
        cx.spawn_in(window, async move |view, cx| {
            while let Ok(interval) = view.update(cx, |view, cx| view.tick_interval(cx)) {
                let timer = cx.background_executor().timer(interval);
                futures::future::select(std::pin::pin!(news.recv()), timer).await;
                let ticked = view.update_in(cx, |view, window, cx| view.tick(window, cx));
                if ticked.is_err() {
                    break;
                }
            }
        })
        .detach();
    }
}
