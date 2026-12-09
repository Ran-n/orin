/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:28:14.881191
+ Revised: 	2026/12/02 16:35:33.188306
*/

//! One cleanup path for window close, shortcuts, and the native test driver.

mod cleanup;
pub(crate) mod recovery;
mod steps;

use super::workspace::Workspace;
use crate::shared::SharedAccess;
use cleanup::Cleanup;
use gpui::{App, AppContext, Context, Window};
use orin_process::launch::native_path;
use orin_update::install::Relaunch;
use std::{
    path::Path,
    sync::mpsc,
    time::{Duration, Instant},
};

/// Quitting takes no longer than this, whatever blocks, but for an install already replacing
/// the program, which is waited for up to `INSTALL_TIME` more.
const SHUTDOWN_LIMIT: Duration = Duration::from_secs(5);
/// Less than the five seconds Windows gives a program before it calls it unresponsive.
const SESSION_END_LIMIT: Duration = Duration::from_secs(4);

/// Runs the cleanup off the UI thread, then quits the application once it has finished.
/// Returns what hears of the end of the cleanup.
fn quit_after(cleanup: Cleanup, cx: &mut Context<Workspace>) -> mpsc::Receiver<()> {
    let (done, finished) = mpsc::channel();
    let cleaned = cx.background_spawn(async move {
        cleanup.run(SHUTDOWN_LIMIT);
        if done.send(()).is_err() {
            tracing::debug!(target: "orin::exit", "Nothing waits for the cleanup any more");
        }
    });
    cx.spawn(async move |_, cx| {
        cleaned.await;
        tracing::debug!(target: "orin::exit", "Cleanup finished; closing the application");
        if let Err(error) = cx.update(|cx| cx.quit()) {
            tracing::debug!(target: "orin::desktop", %error, "Application already exited during shutdown");
        }
    })
    .detach();
    finished
}

/// How the window is quitting.
#[derive(Default)]
pub struct Quitting {
    /// Unsaved edits are lost rather than holding the quit back.
    pub discard_edits: bool,
    /// Hears of the end of the cleanup a quit started.
    pub(crate) cleaned: Option<mpsc::Receiver<()>>,
}

impl Workspace {
    /// Start quitting for `reason`, logged once as the way out, unless unsaved edits hold it back.
    pub fn begin_shutdown(
        &mut self,
        reason: &'static str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.closing(cx) && !self.hold_for_unsaved_edits(reason, cx) {
            self.quit_now(reason, cx);
        }
    }

    /// Quit for `reason`: nothing is in the way any more.
    pub(crate) fn quit_now(&mut self, reason: &'static str, cx: &mut Context<Self>) {
        tracing::info!(target: "orin::exit", reason, "Orin is quitting");
        self.shared.as_mut(cx).closing = true;
        let cleanup = self.hand_over(cx);
        self.quitting.cleaned = Some(quit_after(cleanup, cx));
        cx.notify();
    }

    /// Whether the user's session may end now; unsaved edits hold it back as they hold a quit.
    pub fn session_may_end(&mut self, cx: &mut Context<Self>) -> bool {
        self.closing(cx) || !self.hold_for_unsaved_edits("the session is ending", cx)
    }

    /// The user's session is ending: stop and save here and now, since the system ends Orin as
    /// soon as it has answered. The one cleanup the UI thread waits for.
    pub fn end_session(&mut self, cx: &mut Context<Self>) {
        let quitting = self.closing(cx);
        self.stop_and_save("the session ended", cx);
        if !quitting {
            cx.quit();
        }
    }

    /// Stop and save whenever the application quits without the window having been asked, as
    /// macOS does from the Dock and at log-out. After any other way out there is nothing left.
    pub(crate) fn stop_when_the_app_quits(cx: &mut Context<Self>) {
        cx.on_app_quit(|workspace, cx| {
            // Here and not in the future, which GPUI waits for only a tenth of a second.
            workspace.stop_and_save("the application was told to quit", cx);
            std::future::ready(())
        })
        .detach();
    }

    /// Stop and save on this thread, within the limit; a quit already doing it is waited for.
    fn stop_and_save(&mut self, reason: &'static str, cx: &mut Context<Self>) {
        if self.closing(cx) {
            return self.wait_for_cleanup();
        }
        tracing::info!(target: "orin::exit", reason, "Orin is quitting");
        self.shared.as_mut(cx).closing = true;
        // Counted from here: copying the unsaved text takes part of the same limit.
        let deadline = Instant::now() + SESSION_END_LIMIT;
        self.keep_unsaved_text(cx);
        self.hand_over(cx).run_by(deadline);
    }

    /// The session ended while Orin was quitting: the system ends it on return, so the cleanup
    /// already running is let finish first.
    fn wait_for_cleanup(&mut self) {
        let Some(cleaned) = self.quitting.cleaned.take() else {
            return;
        };
        if let Err(error) = cleaned.recv_timeout(SESSION_END_LIMIT) {
            tracing::warn!(target: "orin::exit", %error, "The session ended before the cleanup did");
        }
    }

    /// Copy each editor's unsaved text to its group's recovery copy. The session can't be held
    /// here, so the text is kept rather than asked about; the path is logged for the user.
    fn keep_unsaved_text(&self, cx: &App) {
        let Some(dir) = self.recovery_folder() else {
            tracing::error!(target: "orin::exit", "Unsaved edits could not be kept: no settings folder");
            return;
        };
        for (group, code) in self.code_views().into_iter().enumerate() {
            let code = code.read(cx);
            let (Some(editor), Some(file)) = (code.editor.as_ref(), code.open_file(cx)) else {
                continue;
            };
            let editor = editor.read(cx);
            if !editor.dirty() {
                continue;
            }
            // Under its folder, so copies from two projects can be told apart.
            let root = self.project_model.read(cx).root().unwrap_or(Path::new(""));
            let file = native_path(&root.join(file));
            match recovery::keep(
                &dir,
                group,
                &recovery::Unsaved {
                    file: &file,
                    text: editor.buffer().text(),
                },
            ) {
                Ok(path) => {
                    tracing::warn!(target: "orin::exit", path = %path.display(), "Unsaved edits kept in a recovery copy")
                }
                Err(error) => {
                    tracing::error!(target: "orin::exit", %error, "Unsaved edits could not be kept")
                }
            }
        }
    }

    /// Whether unsaved edits hold the quit back; the window says so and stays open.
    fn hold_for_unsaved_edits(&mut self, reason: &'static str, cx: &mut Context<Self>) -> bool {
        if self.quitting.discard_edits {
            return false;
        }
        let Some(held) = self.held_by_edits(cx) else {
            return false;
        };
        tracing::info!(target: "orin::exit", reason, "Quitting waits for unsaved edits");
        self.hold(held, cx);
        true
    }

    /// Take what must be stopped out of the window, and copy what must be saved.
    fn hand_over(&mut self, cx: &mut App) -> Cleanup {
        let download = self.update_bar.update(cx, |bar, _| bar.stop_for_shutdown());
        let workers = self.shared.as_mut(cx).workers.take();
        let last_sync = self
            .orin_account
            .update(cx, |account, cx| account.last_sync(cx));
        let history = self
            .agent_list
            .update(cx, |list, cx| list.history_at_close(cx));
        Cleanup {
            download,
            account: self
                .orin_account
                .update(cx, |account, _| account.take_thread()),
            last_sync,
            workers,
            watch: self.project_model.update(cx, |model, _| model.watch.take()),
            agents: self.agent_list.read(cx).sessions_for_quitting(),
            shell: self.terminal.read(cx).session().cloned(),
            receiver: std::mem::replace(&mut self.receiver, crate::events::channel().1),
            writer: self.settings_writer(),
            generation: self.next_settings_generation(),
            settings: self.settings(cx).clone(),
            writable: self.settings_file.final_save(),
            relaunch: self.relaunch_request(cx),
            images: orin_agents::image_store::process_folder(),
            chats: self.agent_list.read(cx).chats_of_this_run(),
            history,
        }
    }

    /// How to start the installed update once this run has ended, when one was asked for.
    fn relaunch_request(&self, cx: &App) -> Option<Relaunch> {
        let executable = self.update_bar.read(cx).state.relaunch_after_quit.clone()?;
        let project = self.project_model.read(cx).project.as_ref();
        Some(Relaunch {
            executable,
            project: project.map(|project| project.root().to_path_buf()),
            settings: self.settings_path.clone(),
            test_driver: self.test_driver,
            replaces: std::process::id(),
        })
    }
}
