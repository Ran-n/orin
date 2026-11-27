// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:03:03.978204
//+ Revised: 	2026/11/25 19:51:11.839522
// -----------------------------------------------------------------------------

//! What waits for the user to say go on: quitting with unsaved edits, or leaving a folder whose
//! agents are in the middle of a turn. The error banner says what holds it up and offers the way
//! on; once the message is gone, so is the offer.

use super::Workspace;
use crate::shared::SharedAccess;
use gpui::{App, Context, Window};
use std::path::PathBuf;

const UNSAVED_EDITS: &str =
    "This file has unsaved edits. Save it before closing, or choose Discard & close.";
const SAVING: &str =
    "Orin closes once the file is saved. Choose Discard & close to close without waiting.";
const WORKING_AGENTS: &str =
    "An agent is working. Wait for it, or choose Stop agents & continue to leave the folder.";

/// A folder to open in place of the open one, or the open one to close.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderChange {
    Open(PathBuf),
    Close,
}

/// What a folder change does about agents in the middle of a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkingAgents {
    /// They hold the change until the user continues.
    Hold,
    /// The user continued: they are stopped.
    Stop,
}

/// What waits for the user to continue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Held {
    Quit,
    /// A quit asked for while the only edits left were on their way to disk.
    QuitAfterSave,
    FolderChange(FolderChange),
}

impl Held {
    /// What the banner says while this waits.
    fn message(&self) -> &'static str {
        match self {
            Self::Quit => UNSAVED_EDITS,
            Self::QuitAfterSave => SAVING,
            Self::FolderChange(_) => WORKING_AGENTS,
        }
    }
}

impl Workspace {
    /// Keep `held` waiting, and say in the banner what holds it up.
    pub(crate) fn hold(&mut self, held: Held, cx: &mut Context<Self>) {
        tracing::info!(target: "orin::desktop", ?held, "Waiting for the user to continue");
        self.fail(held.message(), cx);
        self.held = Some(held);
        cx.notify();
    }

    /// What waits, while the banner still says so: another message replaces the offer too.
    pub(crate) fn held_in_banner(&self, cx: &App) -> Option<&Held> {
        let held = self.held.as_ref()?;
        (self.error(cx) == Some(held.message())).then_some(held)
    }

    /// What the open editors' edits hold a quit back as, if they do: a save on its way to disk
    /// only has to be waited for.
    pub(crate) fn held_by_edits(&self, cx: &App) -> Option<Held> {
        let codes = self.code_views().map(|code| code.read(cx));
        let mut busy = codes.into_iter().filter(|code| code.editor_busy(cx));
        let first = busy.next()?;
        let saving = first.saving(cx) && busy.all(|code| code.saving(cx));
        Some(if saving {
            Held::QuitAfterSave
        } else {
            Held::Quit
        })
    }

    /// Once the edits that held the quit back are saved, the banner has nothing left to say, and
    /// a quit that only waited for the save goes on. Text typed meanwhile holds it as unsaved.
    pub(crate) fn release_saved_edits(&mut self, cx: &mut Context<Self>) {
        let Some(held) = self.held_in_banner(cx).cloned() else {
            return;
        };
        match (held, self.held_by_edits(cx)) {
            (Held::Quit, None) => self.release(cx),
            (Held::QuitAfterSave, None) => {
                self.release(cx);
                self.quit_now("the file was saved", cx);
            }
            (Held::QuitAfterSave, Some(Held::Quit)) => self.hold(Held::Quit, cx),
            _ => {}
        }
    }

    /// Once no agent works any more, nothing holds the folder; the user changes it when they like.
    pub(crate) fn release_finished_agents(&mut self, cx: &mut Context<Self>) {
        let folder = matches!(self.held_in_banner(cx), Some(Held::FolderChange(_)));
        if folder && !self.agent_list.read(cx).busy(cx) {
            self.release(cx);
        }
    }

    /// Nothing waits any more, and the banner stops saying so.
    fn release(&mut self, cx: &mut Context<Self>) {
        self.held = None;
        self.clear_error(cx);
        cx.notify();
    }

    /// Quit and lose the unsaved edits that held it back.
    pub(crate) fn discard_and_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.held = None;
        self.quitting.discard_edits = true;
        self.begin_shutdown("discard and close", window, cx);
    }

    /// Change the folder now, stopping the agents that held it.
    pub(crate) fn stop_agents_and_change(&mut self, change: FolderChange, cx: &mut Context<Self>) {
        self.release(cx);
        self.working_agents = WorkingAgents::Stop;
        self.request_folder_change(change, cx);
    }
}
