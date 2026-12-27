/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:46.168604
+ Revised: 	2026/12/27 04:09:40.279652
*/

//! What the window says about updates: progress, the status line, and why an install failed. The
//! result of a check words itself (`UpdateStatus::message`).

use super::{
    Downloading, UpdateBar,
    clock::{NO_CLOCK, clock, now},
};
use crate::{
    shared::SharedAccess,
    texts::{banner, messages as texts},
};
use gpui::App;
use orin_update::{check::UpdateStatus, release::UpdateError, target::release_target};

const PERCENT: u64 = 100;
const BYTES_PER_MIB: f64 = 1_048_576.0;

/// Why the downloaded release wasn't installed, and what to do instead.
pub(super) fn install_failure(error: &UpdateError, downloading: &Downloading) -> String {
    let Downloading { version, page, .. } = downloading;
    match error {
        UpdateError::Checksum => texts::checksum(version),
        UpdateError::Signature => texts::signature(version),
        UpdateError::Replace { .. } => texts::not_replaced(error.sentence(), page),
        UpdateError::ReplacedMeanwhile => texts::replaced_meanwhile().into(),
        other => texts::not_downloaded(version, other.sentence(), page),
    }
}

impl UpdateBar {
    /// The banner's progress text, like `Downloading Orin 0.3.0… 42 %`.
    pub fn download_text(downloading: &Downloading) -> String {
        let Downloading { version, read, .. } = downloading;
        match downloading.total {
            Some(total) if total > 0 => {
                banner::downloading_percent(version, read * PERCENT / total)
            }
            _ => {
                let size = *read as f64 / BYTES_PER_MIB;
                banner::downloading_size(version, format!("{size:.1}"))
            }
        }
    }

    /// Settings › Updates status line.
    pub fn update_status_text(&self, cx: &App) -> String {
        if release_target().is_none() {
            return UpdateStatus::SourceBuild.message("");
        }
        if self.state.checking {
            return texts::checking().into();
        }
        match (&self.state.status, self.state.checked_at) {
            (Some(status), Some(at)) => status.message(&clock(at, now())),
            (Some(status), None) => status.message(NO_CLOCK),
            (None, _) => self.never_checked_text(cx),
        }
    }

    fn never_checked_text(&self, cx: &App) -> String {
        match self.settings(cx).updates.last_check {
            Some(at) => texts::not_checked_since_start(clock(at, now())),
            None => texts::never_checked().into(),
        }
    }
}
