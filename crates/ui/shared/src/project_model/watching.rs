// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:29.250335
//+ Revised: 	2026/11/26 22:50:39.188745
// -----------------------------------------------------------------------------

//! Coalesced native file notifications keep the tree fresh without polling disk.

use super::{ProjectEvent, ProjectModel, Saving};
use crate::shared::{SharedAccess, WATCH_DROP_THREAD};
use gpui::{App, Context};
use orin_project::{ProjectError, ProjectWatch};
use std::time::{Duration, Instant};

/// Changes are read once they have been quiet this long, so a build is one refresh.
const SETTLE: Duration = Duration::from_millis(250);
/// Changes that never go quiet (a log being written) are read this long after the first.
const LONGEST_WAIT: Duration = Duration::from_secs(2);
const WATCH_FAILED: &str =
    "Automatic refresh could not read a folder change. Use Refresh to try again.";
const WATCHER_UNAVAILABLE: &str =
    "Automatic file refresh is unavailable. Use Refresh to see changes.";

/// Changes noticed but not yet read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Pending {
    first: Instant,
    last: Instant,
}

impl Pending {
    /// `pending` with another change noticed at `now`.
    fn noting(pending: Option<Self>, now: Instant) -> Self {
        Self {
            first: pending.map_or(now, |pending| pending.first),
            last: now,
        }
    }

    /// Whether to read the changes at `now`: they went quiet, or have waited long enough.
    fn is_due(self, now: Instant) -> bool {
        let quiet = now.saturating_duration_since(self.last) >= SETTLE;
        quiet || now.saturating_duration_since(self.first) >= LONGEST_WAIT
    }
}

impl ProjectModel {
    /// Read the settled changes, unless a save is in flight, which would read back as an outside
    /// change.
    pub fn poll_watch(&mut self, saving: Saving, cx: &mut Context<Self>) {
        self.poll_watch_at(saving, Instant::now(), cx);
    }

    /// [`ProjectModel::poll_watch`] at `now`.
    pub fn poll_watch_at(&mut self, saving: Saving, now: Instant, cx: &mut Context<Self>) {
        if self.closing(cx) {
            return;
        }
        self.note_changes(cx);
        let due = self
            .watch_pending
            .is_some_and(|pending| pending.is_due(now));
        if !due || saving == Saving::InFlight {
            return;
        }
        self.watch_pending = None;
        if self.project.is_some() {
            self.reload_tree(cx);
            cx.emit(ProjectEvent::ChangedOnDisk);
        }
    }

    /// Read the tree, Git and what shows them again once the changes next settle, as if one were
    /// seen now: for a read the workers were too busy to take. Without workers nothing would take
    /// it then either, and they don't come back, so nothing is asked.
    pub fn reread_later(&mut self, cx: &App) {
        if self.shared.read(cx).workers.is_some() {
            self.note_change();
        }
    }

    fn note_change(&mut self) {
        self.watch_pending = Some(Pending::noting(self.watch_pending, Instant::now()));
    }

    /// Changes on disk are waiting to settle before they are read.
    pub fn settling(&self) -> bool {
        self.watch_pending.is_some()
    }

    /// Note that something changed on disk, to be read once the changes settle.
    fn note_changes(&mut self, cx: &mut Context<Self>) {
        let Some(watch) = &self.watch else {
            return;
        };
        match watch.take_changed() {
            Ok(true) => self.note_change(),
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(%error, "File notifications failed");
                self.fail(WATCH_FAILED, cx);
                cx.notify();
            }
        }
    }

    /// Watch the newly opened folder; the old watcher is dropped off the UI thread, on a thread of
    /// its own when no worker takes it.
    pub fn replace_watch(
        &mut self,
        watch: Result<ProjectWatch, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        if let Some(old) = self.watch.take() {
            self.run_off_the_ui_thread(WATCH_DROP_THREAD, move || drop(old), cx);
        }
        match watch {
            Ok(watch) => self.watch = Some(watch),
            Err(error) => {
                tracing::warn!(%error, "Folder watcher could not start");
                self.fail(WATCHER_UNAVAILABLE, cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Changes every `step` for `count` times, then whether they are due just after the last.
    fn due_while_changing(step: Duration, count: u32) -> bool {
        let start = Instant::now();
        let noted = (0..count).fold(None, |pending, index| {
            Some(Pending::noting(pending, start + step * index))
        });
        noted.is_some_and(|pending| pending.is_due(start + step * (count - 1)))
    }

    #[test]
    fn regression_changes_that_never_go_quiet_are_read_after_two_seconds() {
        // A log written every 100 ms put every refresh off for ever.
        let step = Duration::from_millis(100);
        assert!(!due_while_changing(step, 20));
        assert!(due_while_changing(step, 21));
    }

    #[test]
    fn unit_quiet_changes_are_read_once_settled() {
        let now = Instant::now();
        let pending = Pending::noting(None, now);
        assert!(!pending.is_due(now + SETTLE - Duration::from_millis(1)));
        assert!(pending.is_due(now + SETTLE));
        let later = now + LONGEST_WAIT * 3;
        assert!(
            !Pending::noting(None, later).is_due(later),
            "a new run starts over"
        );
    }
}
