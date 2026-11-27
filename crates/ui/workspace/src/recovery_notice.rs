// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:58:44.109403
//+ Revised: 	2026/11/26 15:30:46.295004
// -----------------------------------------------------------------------------

//! The start-up notice that unsaved text from the last session was kept in recovery copies. The
//! folder is checked on a worker at start; the window shows the notice while copies are new, and
//! Dismiss remembers that until the next copy is written.

use crate::{
    assets::Icon,
    controls::{ControlSpec, icon},
    events::Event,
    folders::show_in_file_manager,
    shared::SharedAccess,
    shutdown::recovery::{self, FOLDER},
    theme,
    widgets::{banner, banner_text},
    workspace::Workspace,
};
use gpui::{AnyElement, Context, prelude::*};
use std::path::PathBuf;

const KEPT: &str = "Unsaved text from your last session was kept.";

impl Workspace {
    /// The folder the recovery copies are kept in, beside the settings file.
    pub(crate) fn recovery_folder(&self) -> Option<PathBuf> {
        self.store.path().parent().map(|parent| parent.join(FOLDER))
    }

    /// Look on a worker for copies the user hasn't been told about.
    pub(crate) fn check_recovery(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = self.recovery_folder() else {
            tracing::error!(target: "orin::desktop", "Recovery copies not checked: no settings folder");
            return;
        };
        let sender = self.sender.clone();
        let check = move || {
            let checked = recovery::pending(&dir).map_err(|error| {
                tracing::error!(target: "orin::desktop", %error, "Recovery copies could not be checked");
                format!("Orin couldn't check for unsaved text kept at {}: {error}", dir.display())
            });
            let answer = match checked {
                Ok(newest) => Event::RecoveryChecked(newest),
                Err(message) => Event::Stopped(Err(message)),
            };
            if sender.send(answer).is_err() {
                tracing::debug!("Workspace closed during the recovery check");
            }
        };
        self.submit(check, cx);
    }

    /// The start-up check's answer: show the notice while a copy is new.
    pub(crate) fn recovery_checked(&mut self, newest: Option<PathBuf>, cx: &mut Context<Self>) {
        self.recovery_notice = newest;
        cx.notify();
    }

    /// Hide the notice, and remember that on a worker, which then prunes the old copies.
    pub(crate) fn dismiss_recovery(&mut self, cx: &mut Context<Self>) {
        self.recovery_checked(None, cx);
        let Some(dir) = self.recovery_folder() else {
            return;
        };
        let sender = self.sender.clone();
        let dismiss = move || match recovery::dismiss(&dir) {
            Ok(pruned) => {
                tracing::info!(target: "orin::desktop", pruned, "Recovery notice dismissed");
            }
            Err(error) => {
                tracing::error!(target: "orin::desktop", %error, "Recovery notice not remembered");
                let message =
                    format!("Orin couldn't remember that you dismissed the notice: {error}");
                if sender.send(Event::Stopped(Err(message))).is_err() {
                    tracing::debug!("Workspace closed during the dismissal");
                }
            }
        };
        self.submit(dismiss, cx);
    }

    /// The notice while a copy is new: what happened, where it is, and how to hide it.
    pub(super) fn recovery_banner(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let newest = self.recovery_notice.clone()?;
        let colors = theme::colors();
        let row = banner(colors.panel, colors.text)
            .child(icon(Icon::TextFile, colors.text))
            .child(banner_text(KEPT.to_owned()))
            .child(
                ControlSpec::new("show-recovery-folder", &self.controls, cx)
                    .single_press()
                    .text("Show folder", move |_, _, cx| {
                        show_in_file_manager(&newest, cx)
                    }),
            )
            .child(
                // It takes the place of an error's × above it.
                ControlSpec::new("dismiss-recovery", &self.controls, cx)
                    .single_press()
                    .text("Dismiss", |view, _, cx| view.dismiss_recovery(cx)),
            );
        Some(row.into_any_element())
    }
}
