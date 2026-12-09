// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.967937
//+ Revised: 	2026/11/30 03:59:35.967937
// -----------------------------------------------------------------------------

//! The preferences' sync in the window: it watches the settings and sends a change of a synced
//! field once the changes stop, fetches the account's at start-up, after a sign-in and when the
//! window comes back, and applies what comes as the same choice by hand would (shortcuts rebound,
//! a layout switched only once the window can). The states and the merge are
//! [`orin_account::Syncer`]'s; this gives it the clock, the timer and the thread.

mod choices;

use super::OrinAccount;
use crate::shared::SharedAccess;
use gpui::{App, AsyncApp, Context, WeakEntity};
use orin_account::{SyncAnswer, SyncJob, Syncer, preferences::Window};
use orin_settings::WorkspaceSettings;
use std::time::{Duration, Instant};

/// How often a layout waiting for the window to be free is tried again.
const LAYOUT_RETRY: Duration = Duration::from_secs(2);

impl OrinAccount {
    pub fn syncer(&self) -> &Syncer {
        &self.syncer
    }

    /// Watch the settings and fetch the account's preferences: at start-up and after a sign-in.
    pub(super) fn start_sync(&mut self, cx: &mut Context<Self>) {
        if self.settings_watch.is_none() {
            let shared = self.shared.clone();
            self.settings_watch =
                Some(cx.observe(&shared, |account, _, cx| account.settings_changed(cx)));
        }
        if self.flow.signed_in() {
            let job = self.syncer.start(self.settings(cx), now(cx));
            self.send_sync(job, cx);
        }
    }

    /// The window came back: the account's preferences, when the last fetch is 5 minutes old.
    pub fn window_focused(&mut self, cx: &mut Context<Self>) {
        if self.flow.signed_in() && !self.closing(cx) {
            let job = self.syncer.focused(self.settings(cx), now(cx));
            self.send_sync(job, cx);
        }
    }

    /// The settings changed: a change of a synced field is sent once the changes stop.
    fn settings_changed(&mut self, cx: &mut Context<Self>) {
        if self.syncer.changed(self.settings(cx), now(cx)) {
            self.schedule(cx);
        }
    }

    /// The answer of a preferences request sent at `generation`; a late one changes nothing.
    pub fn sync_answered(&mut self, generation: u64, answer: SyncAnswer, cx: &mut Context<Self>) {
        if generation != self.sync_generation {
            tracing::debug!(target: "orin::account", "A preferences answer came after a sign-out");
            return;
        }
        if matches!(&answer, SyncAnswer::Failed(error) if error.signed_out()) {
            // The worker forgot the sign-in; the window follows.
            self.flow.signed_out_elsewhere();
            self.profile.signed_out();
        }
        let busy = self.layout_busy(cx);
        self.syncer.set_layout(busy);
        let at = now(cx);
        let job = self.with_settings(cx, |syncer, settings| syncer.answered(answer, settings, at));
        self.send_sync(job.flatten(), cx);
        self.follow_sign_out(cx);
        self.schedule(cx);
        cx.notify();
    }

    /// A timer went off: a layout that may switch now, a change due, or a retry.
    fn sync_tick(&mut self, cx: &mut Context<Self>) {
        let busy = self.layout_busy(cx);
        self.syncer.set_layout(busy);
        if self.syncer.layout_waiting() {
            self.with_settings(cx, Syncer::release_layout);
        }
        let job = self.syncer.tick(self.settings(cx), now(cx));
        self.send_sync(job, cx);
        self.schedule(cx);
        cx.notify();
    }

    /// The timer for the next tick, replacing the one before.
    pub(super) fn schedule(&mut self, cx: &mut Context<Self>) {
        let at = now(cx);
        let layout = self.syncer.layout_waiting().then(|| at + LAYOUT_RETRY);
        let Some(next) = [self.syncer.next_wake(), layout]
            .into_iter()
            .flatten()
            .min()
        else {
            self.sync_timer = None;
            return;
        };
        let wait = next.saturating_duration_since(at);
        self.sync_timer = Some(cx.spawn(async move |account: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(wait).await;
            if account.update(cx, Self::sync_tick).is_err() {
                tracing::debug!(target: "orin::account", "The window closed before the sync's timer");
            }
        }));
    }

    /// Send `job` with the sync's generation; a thread that can't start is said.
    pub(super) fn send_sync(&mut self, job: Option<SyncJob>, cx: &mut Context<Self>) {
        let Some(job) = job else {
            return;
        };
        if self.closing(cx) {
            return;
        }
        let generation = self.sync_generation;
        let key = job.key();
        let sent = self
            .thread()
            .is_some_and(|thread| thread.send_sync(generation, job));
        if !sent {
            tracing::error!(target: "orin::account", call = key, "A preferences request couldn't be sent");
            let failed = SyncAnswer::Failed(orin_account::AccountError::Unreadable);
            let at = now(cx);
            self.with_settings(cx, |syncer, settings| syncer.answered(failed, settings, at));
        }
        cx.notify();
    }

    /// After a sign-out, here or elsewhere: what was synced is forgotten, and answers still on
    /// their way are dropped.
    pub(super) fn follow_sign_out(&mut self, cx: &mut Context<Self>) {
        if self.flow.signed_in() {
            return;
        }
        self.sync_generation += 1;
        self.sync_timer = None;
        self.with_settings(cx, Syncer::signed_out);
    }

    /// What to send at quit: a change not sent yet.
    pub fn last_sync(&mut self, cx: &mut Context<Self>) -> Option<SyncJob> {
        if !self.flow.signed_in() {
            return None;
        }
        self.syncer.last_send(self.settings(cx))
    }

    /// Run `step` on the sync and the settings; the settings are saved soon when it changed them,
    /// and the shortcuts bound again when they changed. Nothing while Orin quits.
    pub(super) fn with_settings<R>(
        &mut self,
        cx: &mut Context<Self>,
        step: impl FnOnce(&mut Syncer, &mut WorkspaceSettings) -> R,
    ) -> Option<R> {
        if self.closing(cx) {
            return None;
        }
        let shared = self.shared.clone();
        let syncer = &mut self.syncer;
        let (result, rebind) = shared.update(cx, |shared, cx| {
            let before = shared.settings.clone();
            let result = step(syncer, &mut shared.settings);
            if shared.settings != before {
                shared.mark_changed(cx);
            }
            (result, shared.settings.keymap != before.keymap)
        });
        if rebind {
            self.rebind_shortcuts(cx);
        }
        Some(result)
    }

    fn layout_busy(&self, cx: &App) -> Window {
        self.shared.read(cx).layout_window
    }
}

/// The time now, as the window's executor tells it, so tests can move the clock.
pub fn now(cx: &App) -> Instant {
    cx.background_executor().now()
}
