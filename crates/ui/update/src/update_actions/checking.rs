/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:45.960230
+ Revised: 	2026/12/27 04:09:38.961942
*/

//! Checking for a newer release: on a timer, on request, and what the answer changes.

use super::{AutomaticChecks, CHECK_INTERVAL, RETRY_INTERVAL, UpdateBar, clock, now};
use crate::{
    events::{Event, EventSender},
    shared::SharedAccess,
    texts::messages as texts,
};
use gpui::{App, AsyncApp, Context};
use orin_i18n::{Language, within};
use orin_process::outcome;
use orin_update::{
    check::{UpdateStatus, check},
    release::UpdateError,
    source::{Timeouts, sources},
    target::{current_version, release_target},
};
use semver::Version;
use std::time::{Duration, SystemTime};

const CHECK_THREAD: &str = "orin-update";
/// How often a wait looks whether the computer slept through the rest of it.
const LOOK_AGAIN: Duration = Duration::from_secs(60);

/// Why a check runs: asked for by hand with Check now, or on the timer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckKind {
    /// Always checks, and reports a failure in the error banner.
    Manual,
    /// Checks quietly; a failure only tries again later.
    Automatic,
}

/// [`Event::UpdateChecked`](crate::events::Event::UpdateChecked) carries whether the check was
/// asked for by hand.
impl From<bool> for CheckKind {
    fn from(manual: bool) -> Self {
        if manual {
            Self::Manual
        } else {
            Self::Automatic
        }
    }
}

/// The answer of one check, as the window hands it back to the bar.
#[derive(Clone, Debug)]
pub struct CheckedUpdate {
    pub kind: CheckKind,
    pub status: UpdateStatus,
    /// When the answer was found, in seconds since the Unix epoch.
    pub at: u64,
}

impl CheckedUpdate {
    pub(super) fn failed(&self) -> bool {
        matches!(self.status, UpdateStatus::Failed(_))
    }

    /// How long until the next automatic check: sooner after a failed one, and while a release
    /// has no build for this system yet.
    pub(super) fn next_interval(&self) -> Duration {
        match self.status {
            UpdateStatus::Failed(_) | UpdateStatus::NoBuild(_) => RETRY_INTERVAL,
            _ => CHECK_INTERVAL,
        }
    }
}

/// Ask the release sources and send the answer to the window. A check that panics is answered too,
/// so the bar is never left waiting for it.
fn run_check(sender: &EventSender, kind: CheckKind, target: &str, skipped: Option<&Version>) {
    let status = answered(|| {
        let (sources, _) = sources(Timeouts::default());
        check(&sources, &current_version(), Some(target), skipped)
    });
    let checked = Event::UpdateChecked {
        manual: kind == CheckKind::Manual,
        status,
        at: now(),
    };
    if sender.send(checked).is_err() {
        tracing::debug!(target: "orin::update", "window closed before the update check finished");
    }
}

/// The check's answer, or a failure saying it stopped when the check panicked.
fn answered(work: impl FnOnce() -> UpdateStatus) -> UpdateStatus {
    outcome("update check", work).unwrap_or_else(|panicked| {
        let stopped = UpdateError::Io(panicked.to_string());
        UpdateStatus::Failed(vec![("update check", stopped)])
    })
}

/// Wait `delay`, the time the computer slept included, which its timers leave out: the wait is over
/// soon after it wakes.
async fn wait(delay: Duration, cx: &AsyncApp) {
    let begun = SystemTime::now();
    let mut left = delay;
    while !left.is_zero() {
        let slice = left.min(LOOK_AGAIN);
        cx.background_executor().timer(slice).await;
        left -= slice;
        if begun.elapsed().is_ok_and(|passed| passed >= delay) {
            break;
        }
    }
}

impl UpdateBar {
    /// The version not to offer: none once a newer Orin's data was met.
    fn skipped(&self, cx: &App) -> Option<Version> {
        let skipped = self.settings(cx).updates.skipped();
        skipped.filter(|_| self.state.newer_data.is_none())
    }

    fn automatic_checks(&self, cx: &App) -> bool {
        (self.settings(cx).updates.check_automatically || self.state.newer_data.is_some())
            && self.state.automatic_checks == AutomaticChecks::AsSet
            && release_target().is_some()
    }

    /// Arm the next automatic check `delay` from now, replacing any earlier timer.
    pub fn schedule_update_check(&mut self, delay: Duration, cx: &mut Context<Self>) {
        self.state.timer = None;
        if !self.automatic_checks(cx) {
            return;
        }
        tracing::debug!(target: "orin::update", seconds = delay.as_secs(), "next update check scheduled");
        let timer = cx.spawn(async move |view, cx| {
            wait(delay, cx).await;
            let result = view.update(cx, |view, cx| view.timed_check(cx));
            if result.is_err() {
                tracing::debug!(target: "orin::update", "window closed before the update check");
            }
        });
        self.state.timer = Some(timer);
    }

    /// The check a timer armed, unless checks were turned off meanwhile.
    fn timed_check(&mut self, cx: &mut Context<Self>) {
        if self.automatic_checks(cx) && !self.closing(cx) {
            self.check_for_updates(CheckKind::Automatic, cx);
        }
    }

    /// Ask the release sources on the `orin-update` thread; a [`CheckKind::Manual`] check (the
    /// user pressed Check now) always checks and reports failures in the error banner.
    pub fn check_for_updates(&mut self, kind: CheckKind, cx: &mut Context<Self>) {
        if self.state.checking || self.closing(cx) {
            return;
        }
        let Some(target) = release_target() else {
            self.state.status = Some(UpdateStatus::SourceBuild);
            cx.notify();
            return;
        };
        self.state.checking = true;
        let sender = self.sender.clone();
        let skipped = self.skipped(cx);
        let spawned = std::thread::Builder::new()
            .name(CHECK_THREAD.into())
            .spawn(move || run_check(&sender, kind, target, skipped.as_ref()));
        if let Err(error) = spawned {
            self.check_not_started(error, kind, cx);
        }
        cx.notify();
    }

    fn check_not_started(
        &mut self,
        error: std::io::Error,
        kind: CheckKind,
        cx: &mut Context<Self>,
    ) {
        tracing::error!(target: "orin::update", %error, "Update check thread could not start");
        self.state.checking = false;
        if kind == CheckKind::Manual {
            self.fail(texts::check_not_started(), cx);
        }
        self.schedule_update_check(RETRY_INTERVAL, cx);
    }

    pub fn update_checked(&mut self, mut checked: CheckedUpdate, cx: &mut Context<Self>) {
        self.state.checking = false;
        // The final save has its copy of the settings, and nothing is offered as Orin closes.
        if self.closing(cx) {
            return;
        }
        // The version may have been skipped while the check ran.
        let skipped = self.skipped(cx);
        checked.status = checked.status.respecting(skipped.as_ref());
        let interval = self.interval_after(&checked);
        self.record_check(&checked, cx);
        // A failed check says nothing new about releases, so a known offer stays.
        if !(checked.failed() && self.state.offered().is_some()) {
            self.show_check_result(checked.status, checked.at);
        }
        self.schedule_update_check(interval, cx);
        self.changed(cx);
    }

    /// Log the check; a failure asked for by hand is also shown, a success is remembered.
    fn record_check(&mut self, checked: &CheckedUpdate, cx: &mut Context<Self>) {
        let message = || checked.status.message(&clock(checked.at, now()));
        // The log is in English whatever the window speaks.
        let logged = within(Language::English, message);
        if !checked.failed() {
            self.shared.as_mut(cx).settings.updates.last_check = Some(checked.at);
            tracing::info!(target: "orin::update", status = %logged, "Update check finished");
            return;
        }
        tracing::warn!(target: "orin::update", status = %logged, "Update check failed");
        if checked.kind == CheckKind::Manual {
            self.fail(message(), cx);
        }
    }

    fn show_check_result(&mut self, status: UpdateStatus, at: u64) {
        // The close button hides the banner until a different version is offered.
        let known = self.state.offered();
        if status
            .offered()
            .is_some_and(|offered| Some(offered) != known)
        {
            self.state.dismissed = false;
        }
        self.state.status = Some(status);
        self.state.checked_at = Some(at);
    }
}

#[cfg(test)]
mod tests {
    use super::{answered, wait};
    use gpui::TestAppContext;
    use orin_update::check::UpdateStatus;
    use std::{cell::Cell, rc::Rc, time::Duration};

    #[gpui::test]
    fn component_a_long_wait_ends_when_its_time_is_over(cx: &mut TestAppContext) {
        let over = Rc::new(Cell::new(false));
        let ended = over.clone();
        cx.spawn(async move |cx| {
            wait(Duration::from_secs(150), &cx).await;
            ended.set(true);
        })
        .detach();
        for (seconds, expected) in [(60, false), (60, false), (29, false), (1, true)] {
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_secs(seconds));
            cx.run_until_parked();
            assert_eq!(over.get(), expected, "{seconds} s later");
        }
    }

    #[test]
    fn regression_a_panicking_check_answers_with_a_failure() {
        let status = answered(|| panic!("source parser broke"));
        assert!(
            matches!(&status, UpdateStatus::Failed(reasons) if reasons[0].1.to_string().contains("stopped")),
            "{status:?}"
        );
    }

    #[test]
    fn unit_a_check_that_returns_is_its_own_answer() {
        assert!(matches!(
            answered(|| UpdateStatus::UpToDate),
            UpdateStatus::UpToDate
        ));
    }
}
