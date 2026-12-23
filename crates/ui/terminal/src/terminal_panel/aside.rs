/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:39.755082
+ Revised: 	2026/12/23 17:25:39.755082
*/

//! The shells of the projects open but not shown: each goes on with its program and output, and
//! comes back when its project does. One that was still starting joins its project as it arrives.

use super::{ShellFolder, ShellTab, StartedShell, TerminalPanel};
use gpui::Context;
use orin_process::launch::native_path;
use orin_terminal::Session;
use std::{
    path::Path,
    sync::{Arc, Mutex},
};

/// A project's shell while another project is shown.
pub(super) struct ShellAside {
    /// The folder with the generation its shell was started for.
    folder: ShellFolder,
    shell: Option<ShellTab>,
    starting: bool,
}

impl ShellAside {
    fn is_at(&self, root: &Path) -> bool {
        native_path(&self.folder.root) == native_path(root)
    }
}

impl TerminalPanel {
    /// Set the shown project's shell aside, running, before another project is shown. A command
    /// waiting for a shell is dropped with the focus it asked for.
    pub fn set_aside(&mut self) {
        self.input = None;
        self.focus_on_start = true;
        let Some(folder) = self.folder.take() else {
            return;
        };
        self.aside.push(ShellAside {
            folder,
            shell: self.shell.take(),
            starting: std::mem::take(&mut self.starting),
        });
    }

    /// Show the shell of the project at `folder` again; `false` when none is set aside for it.
    pub(super) fn bring_back(&mut self, folder: &ShellFolder) -> bool {
        let Some(place) = self
            .aside
            .iter()
            .position(|shell| shell.is_at(&folder.root))
        else {
            return false;
        };
        let aside = self.aside.remove(place);
        // A shell still starting answers with the generation it was asked with.
        self.folder = Some(aside.folder);
        self.shell = aside.shell;
        self.starting = aside.starting;
        self.focus_on_start = !self.starting;
        true
    }

    /// Give a started shell to the project set aside that waits for it; any other is given back.
    pub(super) fn give_aside(
        &mut self,
        started: StartedShell,
        cx: &mut Context<Self>,
    ) -> Option<StartedShell> {
        let Some(place) = self
            .aside
            .iter()
            .position(|shell| shell.folder.generation == started.generation)
        else {
            return Some(started);
        };
        self.aside[place].starting = false;
        match started.result {
            Ok(session) => self.aside[place].shell = Some(self.shell_tab(session, cx)),
            // Showing the project again starts another.
            Err(error) => {
                tracing::warn!(%error, "Shell start failed in a project not shown");
            }
        }
        None
    }

    pub(super) fn shells_aside(&self) -> impl Iterator<Item = &ShellTab> {
        self.aside.iter().filter_map(|aside| aside.shell.as_ref())
    }

    pub(super) fn poll_aside(&self, cx: &mut Context<Self>) {
        for tab in self.shells_aside() {
            tab.view.update(cx, |view, cx| view.poll_unseen(cx));
        }
    }

    /// Hand over the shell of the project set aside at `root`, to be stopped as it closes.
    pub fn detach_aside(&mut self, root: &Path) -> Option<Arc<Mutex<Session>>> {
        let place = self.aside.iter().position(|shell| shell.is_at(root))?;
        self.aside.remove(place).shell.map(|tab| tab.session)
    }

    /// Every open project's shell, to be stopped as Orin quits.
    pub fn sessions(&self) -> Vec<Arc<Mutex<Session>>> {
        let shells = self.shell.iter().chain(self.shells_aside());
        shells.map(|tab| tab.session.clone()).collect()
    }
}
