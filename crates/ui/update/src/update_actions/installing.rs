// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:46.102504
//+ Revised: 	2026/11/27 02:40:22.981839
// -----------------------------------------------------------------------------

//! Installing the offered release: starting and stopping its download, and what follows it.

use super::{Downloading, UpdateBar, UpdateBarEvent, download_worker::DownloadJob, messages};
use crate::shared::SharedAccess;
use gpui::Context;
use orin_update::{
    cancel::Cancel,
    check::UpdateStatus,
    install::download_dir,
    release::{Asset, Release, UpdateError},
};
use semver::Version;
use std::{path::PathBuf, sync::Arc};

const DOWNLOAD_THREAD: &str = "orin-update-download";
const NO_CACHE_FOLDER: &str = "Orin couldn't find its cache folder to download the update into.";
const DOWNLOAD_NOT_STARTED: &str = "Orin couldn't start downloading the update. Try again.";

/// The update's thread at quit, and what it is doing.
#[derive(Debug)]
pub enum UpdateThread {
    /// Downloading: it stops between chunks, and is waited for like any other stop.
    Stopping(std::thread::JoinHandle<()>),
    /// Replacing the program: cut off, it could leave no program to start, so it is waited for.
    Installing(std::thread::JoinHandle<()>),
}

impl UpdateBar {
    /// Download, verify and install the offered release on the `orin-update-download` thread.
    pub fn install_update(&mut self, cx: &mut Context<Self>) {
        let Some(UpdateStatus::Available {
            release,
            asset,
            checksum,
            signature,
        }) = self.state.status.clone()
        else {
            return;
        };
        if self.state.downloading.is_some() || self.state.installed.is_some() || self.closing(cx) {
            return;
        }
        self.begin_download(release, [asset, checksum, signature], cx);
        cx.notify();
    }

    /// Start the download into the cache folder, or say why it can't start.
    fn begin_download(&mut self, release: Release, files: [Asset; 3], cx: &mut Context<Self>) {
        match download_dir() {
            Some(dir) => {
                let job = self.download_job(release.version, files, dir);
                self.start_download(job, release.page, cx);
            }
            None => self.fail(NO_CACHE_FOLDER, cx),
        }
    }

    /// The job for one release: its file, checksum and signature, in that order.
    fn download_job(
        &mut self,
        version: Version,
        [asset, checksum, signature]: [orin_update::release::Asset; 3],
        dir: PathBuf,
    ) -> DownloadJob {
        // A fresh one, so an earlier Cancel doesn't stop this download.
        self.state.cancel = Arc::new(Cancel::default());
        DownloadJob {
            version,
            asset,
            checksum,
            signature,
            dir,
            cancel: self.state.cancel.clone(),
            sender: self.sender.clone(),
        }
    }

    fn start_download(&mut self, job: DownloadJob, page: String, cx: &mut Context<Self>) {
        self.state.downloading = Some(Downloading {
            version: job.version.clone(),
            page,
            read: 0,
            total: None,
        });
        let spawned = std::thread::Builder::new()
            .name(DOWNLOAD_THREAD.into())
            .spawn(move || job.run());
        match spawned {
            Ok(thread) => self.state.download_thread = Some(thread),
            Err(error) => {
                tracing::error!(target: "orin::update", %error, "Update download thread could not start");
                self.state.downloading = None;
                self.fail(DOWNLOAD_NOT_STARTED, cx);
            }
        }
    }

    /// At quit: a download in progress stops between chunks and its temporary file is deleted;
    /// the thread is handed to the shutdown, which waits for it briefly. One already replacing
    /// the program is handed over as such, to be waited for until it is done.
    pub fn stop_for_shutdown(&mut self) -> Option<UpdateThread> {
        let thread = self.state.download_thread.take()?;
        if self.state.cancel.request() {
            return Some(UpdateThread::Stopping(thread));
        }
        tracing::info!(target: "orin::update", "Quitting while the update is being installed");
        Some(UpdateThread::Installing(thread))
    }

    /// Stop the download in progress; its temporary file is deleted. Once the program is being
    /// replaced it is too late, and the button that asked is dimmed.
    pub fn cancel_update(&mut self, cx: &mut Context<Self>) {
        if self.state.downloading.is_some() {
            let accepted = self.state.cancel.request();
            tracing::info!(target: "orin::update", accepted, "Update download cancel requested");
            cx.notify();
        }
    }

    pub fn update_progress(&mut self, read: u64, total: Option<u64>, cx: &mut Context<Self>) {
        if let Some(downloading) = &mut self.state.downloading {
            downloading.read = read;
            downloading.total = total;
            cx.notify();
        }
    }

    pub fn update_installed(
        &mut self,
        result: Result<(Version, PathBuf), UpdateError>,
        cx: &mut Context<Self>,
    ) {
        let Some(downloading) = self.state.downloading.take() else {
            return;
        };
        // Nothing is being installed any more, so quitting later stops nothing.
        self.state.cancel = Arc::new(Cancel::default());
        match result {
            Ok(installed) => {
                self.state.installed = Some(installed);
                // The shell restarts now, or waits for busy agents and lets the banner offer it.
                cx.emit(UpdateBarEvent::Installed);
            }
            Err(UpdateError::Cancelled) => {}
            Err(error) => self.fail(messages::install_failure(&error, &downloading), cx),
        }
        cx.notify();
    }

    /// Ask to quit and start the installed version. If quitting stops for unsaved edits, the
    /// restart stays requested, so Discard & close (or closing after saving) starts the new
    /// version.
    pub fn restart_into_update(&mut self, cx: &mut Context<Self>) {
        let Some((_, executable)) = &self.state.installed else {
            return;
        };
        self.state.relaunch_after_quit = Some(executable.clone());
        cx.emit(UpdateBarEvent::RestartRequested);
    }
}
