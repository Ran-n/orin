// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:46.035248
//+ Revised: 	2026/11/25 19:51:09.321805
// -----------------------------------------------------------------------------

//! The work of the `orin-update-download` thread: download, verify, install, report.

use crate::events::{Event, EventSender};
use orin_process::outcome;
use orin_update::{
    cancel::Cancel,
    download::{Download, Proof, download},
    install::{check_replaceable, install, running_executable},
    release::{Asset, UpdateError},
    signature::release_keys,
    source::{Http, Timeouts, sources},
};
use semver::Version;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// A mebibyte as a shift: without a declared size, progress is reported per MiB.
const MIB_SHIFT: u32 = 20;
const PERCENT: u64 = 100;

/// One release to download and install, with what the thread needs to report and to stop.
pub(super) struct DownloadJob {
    pub(super) version: Version,
    pub(super) asset: Asset,
    pub(super) checksum: Asset,
    pub(super) signature: Asset,
    /// Where the download is kept until it is verified.
    pub(super) dir: PathBuf,
    pub(super) cancel: Arc<Cancel>,
    pub(super) sender: EventSender,
}

/// The download's result, or an error saying it stopped when the work panicked: the banner waits
/// for an answer either way.
fn answered(work: impl FnOnce() -> Result<PathBuf, UpdateError>) -> Result<PathBuf, UpdateError> {
    outcome("update download", work)
        .unwrap_or_else(|panicked| Err(UpdateError::Io(panicked.to_string())))
}

/// The whole percent downloaded, or the whole MiB when the size isn't known.
fn progress_step(read: u64, total: Option<u64>) -> u64 {
    total.map_or(read >> MIB_SHIFT, |total| read * PERCENT / total.max(1))
}

impl DownloadJob {
    pub(super) fn run(self) {
        let result = answered(|| self.download_and_install())
            .map(|executable| (self.version.clone(), executable));
        match &result {
            Err(UpdateError::Cancelled) | Ok(_) => {}
            Err(error) => tracing::error!(target: "orin::update", %error, "Update failed"),
        }
        if self.sender.send(Event::UpdateInstalled(result)).is_err() {
            tracing::debug!(target: "orin::update", "window closed before the update finished");
        }
    }

    /// The installed executable's path.
    fn download_and_install(&self) -> Result<PathBuf, UpdateError> {
        let (_, http) = sources(Timeouts::default());
        self.install_over(&running_executable()?, &http)
    }

    /// Download the release over `http` and put it in the place of `executable`, the running one.
    fn install_over(&self, executable: &Path, http: &Http) -> Result<PathBuf, UpdateError> {
        // Asked before the download, which would be for nothing.
        check_replaceable(executable)?;
        let keys = release_keys();
        let proof = Proof {
            checksum: &self.checksum,
            signature: &self.signature,
            version: &self.version,
            keys: &keys,
        };
        let progress = self.progress();
        let job = Download {
            asset: &self.asset,
            proof,
            dir: &self.dir,
        };
        let file = download(http, job, &self.cancel, progress)?;
        // Quit or Cancel during the hash check must not replace the binary, and neither counts any
        // more once the replacing has begun.
        if !self.cancel.begin_install() {
            tracing::info!(target: "orin::update", "Update cancelled before install");
            return Err(UpdateError::Cancelled);
        }
        install(file)
    }

    /// Reports progress to the window: one event per step keeps the channel quiet.
    fn progress(&self) -> impl FnMut(u64, Option<u64>) + '_ {
        let mut last_step = None;
        move |read, total| {
            let step = progress_step(read, total);
            if last_step == Some(step) {
                return;
            }
            last_step = Some(step);
            tracing::debug!(target: "orin::update", step, "update download progress");
            let progress = Event::UpdateProgress { read, total };
            if self.sender.send(progress).is_err() {
                tracing::debug!(target: "orin::update", "window closed during the update download");
            }
        }
    }
}

#[cfg(test)]
mod tests;
