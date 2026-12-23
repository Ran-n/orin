/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:29.627474
+ Revised: 	2026/12/23 17:25:53.722752
*/

//! The terminal: one shell in the project's folder, started on request or as the project opens,
//! and drawn in whatever box its parent gives it.
//!
//! It is a component of its own, so a layout can show it as a column or a drawer without
//! changes; the shell only tells it which folder shells start in and which tools they find.

mod aside;
mod lifecycle;
mod shell_work;
#[cfg(all(test, feature = "test-support"))]
mod tests;

use super::{
    assets::Icon,
    controls::Controls,
    events::EventSender,
    shared::{Shared, SharedAccess},
    terminal_view::TerminalView,
    theme,
    widgets::empty_state,
};
use gpui::{Context, Entity, EventEmitter, Window, div, prelude::*, rgb};
use orin_terminal::{Session, TerminalSnapshot};
use std::{
    ffi::OsString,
    sync::{Arc, Mutex},
};

const START_A_SHELL: &str =
    "Start a shell to run tests, inspect your environment, or build the project.";
const OPEN_A_PROJECT: &str = "Open a project to start a shell in its folder.";
const STARTING: &str = "Starting the shell…";

/// What the panel says while no shell runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Waiting {
    NoFolder,
    Idle,
    Starting,
}

fn waiting_message(state: Waiting) -> &'static str {
    match state {
        Waiting::NoFolder => OPEN_A_PROJECT,
        Waiting::Idle => START_A_SHELL,
        Waiting::Starting => STARTING,
    }
}

/// The running shell: its view and the session behind it.
pub struct ShellTab {
    pub view: Entity<TerminalView>,
    pub session: Arc<Mutex<Session>>,
}

pub use crate::shell_data::ShellFolder;

/// A shell the worker started, or why it couldn't, for the folder of `generation`.
pub struct StartedShell {
    pub generation: u64,
    pub result: anyhow::Result<Session>,
}

pub struct TerminalPanel {
    shared: Entity<Shared>,
    controls: Controls,
    sender: EventSender,
    shell: Option<ShellTab>,
    /// A shell is being started.
    starting: bool,
    /// A command typed into the shell as soon as it starts (an agent sign-in).
    input: Option<String>,
    /// Move keyboard focus to the shell when it starts; not for the automatic start.
    focus_on_start: bool,
    folder: Option<ShellFolder>,
    /// The `PATH` shells get, with the user's tool folders.
    tool_path: Option<OsString>,
    /// The shells of the projects open but not shown.
    aside: Vec<aside::ShellAside>,
}

/// What the panel asks of the window around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalEvent {
    /// A shell the user asked for started: make sure the terminal is open.
    Shown,
}

impl EventEmitter<TerminalEvent> for TerminalPanel {}

impl SharedAccess for TerminalPanel {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl TerminalPanel {
    pub fn new(
        shared: Entity<Shared>,
        controls: Controls,
        sender: EventSender,
        tool_path: Option<OsString>,
    ) -> Self {
        Self {
            shared,
            controls,
            sender,
            shell: None,
            starting: false,
            input: None,
            focus_on_start: true,
            folder: None,
            tool_path,
            aside: Vec::new(),
        }
    }

    /// Put the keyboard in the shell, or in the next one to start when none runs yet.
    pub fn focus(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        match &self.shell {
            Some(tab) => window.focus(&tab.view.read(cx).focus),
            None => self.focus_on_start = true,
        }
    }

    /// Where shells start from now on; `None` once the project is closed. The shell of a project
    /// set aside comes back with it; one still starting for a closed folder is stopped when it
    /// arrives.
    pub fn set_folder(&mut self, folder: Option<ShellFolder>) {
        if let Some(folder) = folder.as_ref().filter(|_| self.folder.is_none())
            && self.bring_back(folder)
        {
            return;
        }
        if folder != self.folder {
            self.input = None;
        }
        self.folder = folder;
    }

    pub fn set_tool_path(&mut self, tool_path: Option<OsString>) {
        self.tool_path = tool_path;
    }

    pub fn running(&self, cx: &gpui::App) -> bool {
        self.shell
            .as_ref()
            .is_some_and(|tab| tab.view.read(cx).running())
    }

    /// A shell is being started and hasn't answered yet.
    pub fn starting(&self) -> bool {
        self.starting
    }

    fn waiting(&self) -> Waiting {
        if self.folder.is_none() {
            Waiting::NoFolder
        } else if self.starting {
            Waiting::Starting
        } else {
            Waiting::Idle
        }
    }

    /// Start can be pressed: a folder is open and no shell runs or starts.
    pub fn can_start(&self, cx: &gpui::App) -> bool {
        self.folder.is_some() && !self.running(cx) && !self.starting && !self.closing(cx)
    }

    pub fn snapshot<'a>(&self, cx: &'a gpui::App) -> Option<&'a TerminalSnapshot> {
        self.shell.as_ref().map(|tab| &tab.view.read(cx).snapshot)
    }

    pub fn session(&self) -> Option<&Arc<Mutex<Session>>> {
        self.shell.as_ref().map(|tab| &tab.session)
    }
}

impl Render for TerminalPanel {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(tab) = &self.shell else {
            return empty_state(Icon::Terminal, waiting_message(self.waiting()));
        };
        div()
            .size_full()
            .p_2()
            .bg(rgb(theme::colors().background))
            .child(tab.view.clone())
            .into_any_element()
    }
}

#[cfg(test)]
mod waiting_tests {
    use super::{Waiting, waiting_message};

    #[test]
    fn unit_while_a_shell_starts_the_panel_says_so() {
        // The panel showed the same invitation until the shell was up, so a click looked ignored.
        assert_eq!(waiting_message(Waiting::Starting), "Starting the shell…");
        assert_ne!(
            waiting_message(Waiting::Idle),
            waiting_message(Waiting::Starting)
        );
        assert_ne!(
            waiting_message(Waiting::NoFolder),
            waiting_message(Waiting::Idle)
        );
    }
}
