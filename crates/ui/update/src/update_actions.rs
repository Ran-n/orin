// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/13 17:30:07.679171
//+ Revised: 	2026/11/27 02:40:23.051971
// -----------------------------------------------------------------------------

//! Update checks and installs, wired to the window: timers, worker threads, banner state.
//!
//! Network work runs on dedicated `orin-update*` threads, never on the UI thread or the shared
//! worker pool, because a slow request must not hold one of the pool's few slots. A check still
//! running at quit is abandoned (it only reads); a download is cancelled, its file deleted, and
//! quitting waits a few seconds for its thread, so that Orin doesn't exit halfway through replacing
//! itself.

mod auto_check;
mod banner;
#[cfg(all(test, feature = "test-support"))]
mod bar_tests;
mod checking;
mod choices;
mod clock;
mod download_worker;
mod installing;
mod messages;
#[cfg(all(test, feature = "test-support"))]
mod press_tests;
mod section;
#[cfg(test)]
mod tests;

pub use checking::{CheckKind, CheckedUpdate};
pub use clock::{clock, now};
pub use installing::UpdateThread;
pub use section::UpdatesSection;

use super::{
    controls::Controls,
    events::EventSender,
    shared::{Shared, SharedAccess},
};
use gpui::{Entity, EventEmitter, Task};
use orin_update::{cancel::Cancel, check::UpdateStatus};
use semver::Version;
use std::{path::PathBuf, sync::Arc, thread::JoinHandle, time::Duration};

/// The first automatic check waits a minute, so it doesn't compete with opening the project.
const FIRST_CHECK: Duration = Duration::from_secs(60);
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
/// After a failed automatic check: try again later without nagging.
const RETRY_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// A download in progress, for the banner's percentage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Downloading {
    pub version: Version,
    /// The release page, for the error message; a check finishing mid-download may replace
    /// the offer it came from.
    pub page: String,
    pub read: u64,
    pub total: Option<u64>,
}

/// Everything the window knows about updates.
#[derive(Default)]
pub struct UpdateState {
    /// The last check's result, if Orin checked since it started.
    pub status: Option<UpdateStatus>,
    /// When that result was found, in seconds since the Unix epoch.
    pub checked_at: Option<u64>,
    pub checking: bool,
    /// The banner was closed with ✕; it stays hidden until the next start.
    pub dismissed: bool,
    pub downloading: Option<Downloading>,
    /// The version now on disk and the file to start it from.
    pub installed: Option<(Version, PathBuf)>,
    /// Asked on quit or Cancel so the download stops between chunks; a new one per download.
    pub cancel: Arc<Cancel>,
    /// The download thread, joined (briefly) at quit.
    pub download_thread: Option<JoinHandle<()>>,
    /// Start the new version once shutdown has saved the settings.
    pub relaunch_after_quit: Option<PathBuf>,
    /// The wait for the next automatic check; replacing it ends the one before.
    timer: Option<Task<()>>,
    /// Under the test driver automatic checks are always off, so tests never touch the network.
    pub automatic_checks: AutomaticChecks,
}

/// Whether automatic checks may run at all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutomaticChecks {
    /// As the person set them in Settings › Updates.
    #[default]
    AsSet,
    /// Never, whatever the setting: the test driver runs the window.
    Never,
}

impl UpdateState {
    pub fn new(automatic_checks: AutomaticChecks) -> Self {
        Self {
            automatic_checks,
            ..Self::default()
        }
    }

    /// The version the last check offered, if it offered one.
    fn offered(&self) -> Option<&Version> {
        self.status.as_ref().and_then(UpdateStatus::offered)
    }

    /// The banner shows an offered release, a download, or an installed update.
    pub fn banner_visible(&self) -> bool {
        let offered = !self.dismissed && self.offered().is_some();
        self.installed.is_some() || self.downloading.is_some() || offered
    }
}

/// The update banner, and the checks and installs behind it and Settings › Updates.
pub struct UpdateBar {
    pub state: UpdateState,
    shared: Entity<Shared>,
    controls: Controls,
    /// Where the update threads send their answers; the shell hands them back to this bar.
    sender: EventSender,
}

/// What the bar asks of the window around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateBarEvent {
    /// A new version is on disk: restart into it unless agents are busy.
    Installed,
    /// Quit now, then start the installed version.
    RestartRequested,
}

impl EventEmitter<UpdateBarEvent> for UpdateBar {}

impl SharedAccess for UpdateBar {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl UpdateBar {
    pub fn new(
        automatic_checks: AutomaticChecks,
        shared: Entity<Shared>,
        controls: Controls,
        sender: EventSender,
    ) -> Self {
        Self {
            state: UpdateState::new(automatic_checks),
            shared,
            controls,
            sender,
        }
    }

    /// The banner is on screen.
    pub fn visible(&self) -> bool {
        self.state.banner_visible()
    }
}

/// How long until the next automatic check, given the last successful one. A last check in the
/// future (a clock set back, or an edited settings file) waits at most one interval.
pub fn next_check_delay(last_check: Option<u64>, now: u64) -> Duration {
    let due = last_check.map_or(Duration::ZERO, |last| {
        Duration::from_secs(
            last.saturating_add(CHECK_INTERVAL.as_secs())
                .saturating_sub(now)
                .min(CHECK_INTERVAL.as_secs()),
        )
    });
    due.max(FIRST_CHECK)
}
