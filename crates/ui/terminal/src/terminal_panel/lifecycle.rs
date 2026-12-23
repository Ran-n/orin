/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:29.558702
+ Revised: 	2026/12/23 17:25:53.867225
*/

//! Starting, stopping and polling the terminal's shell, and handing it over at project close.

use super::shell_work::{
    not_typed_because, shell_idle, spawn_shell, starting_for_another, stop_in_background,
    stop_session,
};
use super::{ShellFolder, ShellTab, StartedShell, TerminalEvent, TerminalPanel};
use crate::{events::Event, shared::SharedAccess, terminal_view::TerminalView};
use gpui::{App, Context, Window, prelude::*};
use orin_terminal::Session;
use std::sync::{Arc, Mutex};

const INPUT_ID: &str = "terminal-input";
const START_FAILED: &str =
    "The terminal could not start. Check that your system shell is available.";

impl TerminalPanel {
    pub fn launch(&mut self, cx: &mut Context<Self>) {
        if self.closing(cx) || self.starting || self.running(cx) {
            return;
        }
        let Some(folder) = self.folder.clone() else {
            return;
        };
        if self.start_shell_in(folder, cx) {
            self.starting = true;
            cx.notify();
        }
    }

    /// Start the shell in `folder` on the worker; `true` when the worker took the job.
    fn start_shell_in(&mut self, folder: ShellFolder, cx: &mut Context<Self>) -> bool {
        let sender = self.sender.clone();
        let tool_path = self.tool_path.clone();
        self.submit(
            move || {
                let ShellFolder { root, generation } = folder;
                let result = spawn_shell(&root, tool_path.as_deref());
                if sender.send(Event::Shell { generation, result }).is_err() {
                    tracing::debug!("Workspace closed during shell start");
                }
            },
            cx,
        )
    }

    /// Start the default shell without taking focus, as a project opens.
    pub fn autostart(&mut self, cx: &mut Context<Self>) {
        if self.shell.is_some() || self.starting || self.closing(cx) {
            return;
        }
        tracing::info!(target: "orin::terminal", "starting the default shell for the project");
        self.focus_on_start = false;
        self.launch(cx);
        if !self.starting {
            self.focus_on_start = true;
        }
    }

    /// Type `line` into the shell and focus it, starting one first when none runs. A shell running
    /// a program of its own is not typed into: the keys would reach that program.
    pub fn run_command(&mut self, line: String, window: &mut Window, cx: &mut Context<Self>) {
        match &self.shell {
            Some(tab) if tab.view.read(cx).running() => {
                let view = tab.view.clone();
                window.focus(&view.read(cx).focus);
                self.type_when_idle(tab.session.clone(), line, cx);
            }
            // The shell starts for one command: a second would reach the program the first runs.
            _ if self.input.is_some() => {
                self.fail(starting_for_another(&line), cx);
            }
            _ => {
                self.input = Some(line);
                self.focus_on_start = true;
                self.launch_for_input(cx);
            }
        }
    }

    /// Type `line` once the shell is known to run nothing of its own; counting its processes reads
    /// the system's process list, so it is done off the UI thread.
    fn type_when_idle(&self, session: Arc<Mutex<Session>>, line: String, cx: &mut Context<Self>) {
        let Some(view) = self.shell.as_ref().map(|tab| tab.view.clone()) else {
            return;
        };
        let idle = cx.background_spawn(async move { shell_idle(&session) });
        cx.spawn(async move |_, cx| {
            let idle = idle.await;
            let typed = view.update(cx, |view, cx| match not_typed_because(idle, &line) {
                None => view.send(line.as_bytes(), cx),
                Some(why) => {
                    view.error = Some(why);
                    cx.notify();
                }
            });
            if typed.is_err() {
                tracing::debug!(target: "orin::terminal", "the terminal closed before the command was typed");
            }
        })
        .detach();
    }

    /// Start the shell the waiting command is typed into. A refused start has none, and a later
    /// one must not get it.
    fn launch_for_input(&mut self, cx: &mut Context<Self>) {
        self.launch(cx);
        if !self.starting {
            self.input = None;
        }
    }

    pub fn shell_ready(
        &mut self,
        started: StartedShell,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(started) = self.give_aside(started, cx) else {
            return;
        };
        self.starting = false;
        if !self.is_current_folder(started.generation, cx) {
            return self.start_in_the_folder_open_now(started.result, cx);
        }
        match started.result {
            Ok(session) => self.show_shell(session, window, cx),
            // A command typed for a shell that never started is not typed into a later one.
            Err(error) => {
                tracing::warn!(%error, "Shell start failed");
                self.input = None;
                self.fail(START_FAILED, cx);
            }
        }
        cx.notify();
    }

    /// A shell arrived for a folder the project has since left: it goes, and the folder open now
    /// gets the one its start had to wait for, with what was typed meanwhile.
    fn start_in_the_folder_open_now(
        &mut self,
        stale: anyhow::Result<Session>,
        cx: &mut Context<Self>,
    ) {
        match stale {
            Ok(session) => stop_in_background(Arc::new(Mutex::new(session))),
            Err(error) => tracing::warn!(%error, "Shell start failed in a folder since closed"),
        }
        if self.input.is_some() {
            self.launch_for_input(cx);
        } else {
            self.autostart(cx);
        }
        cx.notify();
    }

    /// Whether the project still has the folder a shell started in, and is not closing.
    fn is_current_folder(&self, generation: u64, cx: &App) -> bool {
        self.folder
            .as_ref()
            .is_some_and(|folder| folder.generation == generation)
            && !self.closing(cx)
    }

    /// Show the started shell, with the focus and input it was started for.
    fn show_shell(&mut self, session: Session, window: &mut Window, cx: &mut Context<Self>) {
        let ShellTab { view, session } = self.shell_tab(session, cx);
        // A shell started for the project waits, unseen, until the terminal is opened.
        let asked = std::mem::replace(&mut self.focus_on_start, true);
        if asked {
            window.focus(&view.read(cx).focus);
        }
        if let Some(line) = self.input.take() {
            view.update(cx, |view, cx| view.send(line.as_bytes(), cx));
        }
        if let Some(ended) = self.shell.replace(ShellTab { view, session }) {
            stop_in_background(ended.session);
        }
        if asked {
            cx.emit(TerminalEvent::Shown);
        }
    }

    /// The view of a shell that has started, which the panel redraws with.
    pub(super) fn shell_tab(&self, session: Session, cx: &mut Context<Self>) -> ShellTab {
        let session = Arc::new(Mutex::new(session));
        let (handle, controls) = (session.clone(), self.controls.clone());
        let view = cx.new(|cx| TerminalView::new(handle, controls, INPUT_ID.into(), cx));
        cx.observe(&view, |_, _, cx| cx.notify()).detach();
        ShellTab { view, session }
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = &self.shell else {
            return;
        };
        let session = tab.session.clone();
        let sender = self.sender.clone();
        self.submit(
            move || {
                if sender.send(Event::Stopped(stop_session(&session))).is_err() {
                    tracing::debug!("Workspace closed during shell stop");
                }
            },
            cx,
        );
        cx.notify();
    }

    pub fn poll(&mut self, cx: &mut Context<Self>) {
        if let Some(tab) = &self.shell {
            tab.view.update(cx, |view, cx| view.poll(cx));
        }
        self.poll_aside(cx);
    }

    /// The shell has input waiting to be written.
    pub fn catching_up(&self, cx: &App) -> bool {
        let mut shells = self.shell.iter().chain(self.shells_aside());
        shells.any(|tab| tab.view.read(cx).catching_up())
    }

    /// Hand the shell's session over to be stopped with the project it belonged to.
    pub fn detach(&mut self) -> Option<Arc<Mutex<Session>>> {
        self.input = None;
        self.shell.take().map(|tab| tab.session)
    }
}

#[cfg(test)]
mod idle_tests {
    use super::not_typed_because;

    #[test]
    fn regression_a_failed_busy_check_is_not_called_a_running_program() {
        // A process count that failed said the terminal was running a program.
        let said = not_typed_because(Err(anyhow::anyhow!("no list")), "claude login\r").unwrap();
        assert!(!said.starts_with("The terminal is running"), "{said}");
        assert!(said.contains("claude login there yourself"), "{said}");
        let busy = not_typed_because(Ok(false), "claude login\r").unwrap();
        assert!(busy.starts_with("The terminal is running"), "{busy}");
        assert_eq!(not_typed_because(Ok(true), "claude login\r"), None);
    }
}
