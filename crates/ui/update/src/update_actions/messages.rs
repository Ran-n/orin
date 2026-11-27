// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:46.168604
//+ Revised: 	2026/11/25 19:51:09.435632
// -----------------------------------------------------------------------------

//! What the window says about updates: progress, the status line, and why an install failed. The
//! result of a check words itself (`UpdateStatus::message`).

use super::{
    Downloading, UpdateBar,
    clock::{NO_CLOCK, clock, now},
};
use crate::shared::SharedAccess;
use gpui::App;
use orin_update::{check::UpdateStatus, release::UpdateError, target::release_target};

const PERCENT: u64 = 100;
const BYTES_PER_MIB: f64 = 1_048_576.0;

/// Why the downloaded release wasn't installed, and what to do instead.
pub(super) fn install_failure(error: &UpdateError, downloading: &Downloading) -> String {
    let Downloading { version, page, .. } = downloading;
    match error {
        UpdateError::Checksum => format!(
            "The download of Orin {version} didn't match its checksum, so it wasn't installed."
        ),
        UpdateError::Signature => format!(
            "The download of Orin {version} isn't signed with Orin's release key, so it wasn't installed."
        ),
        UpdateError::Replace { .. } => {
            format!("{error}. Download it from the release page instead: {page}")
        }
        UpdateError::ReplacedMeanwhile => {
            "This copy of Orin was already updated or moved since it started. Close it and start Orin again."
                .into()
        }
        other => format!(
            "Orin {version} couldn't be downloaded: {other}. Try again, or download it from {page}"
        ),
    }
}

impl UpdateBar {
    /// The banner's progress text, like `Downloading Orin 0.3.0… 42 %`.
    pub fn download_text(downloading: &Downloading) -> String {
        let Downloading { version, read, .. } = downloading;
        match downloading.total {
            Some(total) if total > 0 => {
                format!("Downloading Orin {version}… {} %", read * PERCENT / total)
            }
            _ => format!(
                "Downloading Orin {version}… {:.1} MiB",
                *read as f64 / BYTES_PER_MIB
            ),
        }
    }

    /// Settings › Updates status line.
    pub fn update_status_text(&self, cx: &App) -> String {
        if release_target().is_none() {
            return UpdateStatus::SourceBuild.message("");
        }
        if self.state.checking {
            return "Checking…".into();
        }
        match (&self.state.status, self.state.checked_at) {
            (Some(status), Some(at)) => status.message(&clock(at, now())),
            (Some(status), None) => status.message(NO_CLOCK),
            (None, _) => self.never_checked_text(cx),
        }
    }

    fn never_checked_text(&self, cx: &App) -> String {
        match self.settings(cx).updates.last_check {
            Some(at) => format!(
                "Not checked since Orin started (last check at {}).",
                clock(at, now())
            ),
            None => "Not checked yet.".into(),
        }
    }
}
