/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.474854
+ Revised: 	2026/12/23 17:26:01.611506
*/

//! Saving the open documents before a message goes to an agent (Settings › Agents › Save open
//! files before sending): each editor group's document with unsaved edits is saved as Ctrl+S
//! saves it, and the held message goes once every save is on disk. A document whose file changed
//! on disk isn't saved over it: the message stays with a note; a save that fails keeps it with
//! the save's own error.
//!
//! Doesn't own: holding the message (`orin-ui-agents` `agent_view/save_gate.rs`) or the save
//! (`orin-ui-editor` `code_view/file_io.rs`).

use super::Workspace;
use crate::shared::SharedAccess;
use gpui::{Context, EntityId};
use orin_project::{FileContent, ProjectError};

/// The editor groups a document can be open in.
const GROUPS: [usize; 2] = [0, 1];

/// The saves under way for messages held, and the sessions whose messages wait for them.
#[derive(Debug, Default)]
pub struct SendSaves {
    groups: Vec<usize>,
    sessions: Vec<EntityId>,
}

/// What a group's document needs before a message goes.
enum Before {
    Nothing,
    /// Its save is on its way (just started, or started by Ctrl+S).
    Saving,
    /// It can't be saved over the file on disk.
    Refused(String),
}

impl Workspace {
    /// No save is awaited for a held message.
    #[cfg(test)]
    pub(crate) fn send_saves_idle(&self) -> bool {
        self.send_saves.groups.is_empty() && self.send_saves.sessions.is_empty()
    }

    /// The session `session` holds a message: save what needs saving, then let it go.
    pub(crate) fn save_before_send(&mut self, session: EntityId, cx: &mut Context<Self>) {
        if self.agent_list.read(cx).is_aside(session) {
            // Its project was left meanwhile: what the editor shows now is another's.
            return self.tell_session(session, Ok(()), cx);
        }
        let mut saving = Vec::new();
        for group in GROUPS {
            match self.prepare_group(group, cx) {
                Before::Nothing => {}
                Before::Saving => saving.push(group),
                Before::Refused(why) => return self.tell_session(session, Err(why), cx),
            }
        }
        if saving.is_empty() && self.send_saves.groups.is_empty() {
            return self.tell_session(session, Ok(()), cx);
        }
        tracing::info!(target: "orin::agents", groups = ?saving, "documents saved before a message goes");
        for group in saving {
            if !self.send_saves.groups.contains(&group) {
                self.send_saves.groups.push(group);
            }
        }
        self.send_saves.sessions.push(session);
    }

    /// Start saving `group`'s document when it has unsaved edits; refused when its file changed on
    /// disk since it was read.
    fn prepare_group(&mut self, group: usize, cx: &mut Context<Self>) -> Before {
        let code = self.code_view_for(group).clone();
        let Some(editor) = code.read(cx).editor.clone() else {
            return Before::Nothing;
        };
        let (dirty, saving, conflict) = {
            let editor = editor.read(cx);
            (editor.dirty(), editor.saving, editor.disk.conflict())
        };
        if saving {
            return Before::Saving;
        }
        if !dirty {
            return Before::Nothing;
        }
        if conflict {
            let path = self
                .settings(cx)
                .document_file(group)
                .cloned()
                .unwrap_or_default();
            return Before::Refused(format!(
                "{} changed on disk: save or reload it, then send",
                path.display()
            ));
        }
        code.update(cx, |code, cx| code.save_editor(cx));
        if editor.read(cx).saving {
            Before::Saving
        } else {
            // The save couldn't start (no worker): it is no reason to hold the message for ever.
            Before::Refused(
                "The open file couldn't be saved now. Try again in a moment.".to_owned(),
            )
        }
    }

    /// `group`'s save finished with `result`: a failure lets the held messages know why; the last
    /// save lets them go.
    pub(crate) fn send_save_finished(
        &mut self,
        group: usize,
        result: &Result<FileContent, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        if !self.send_saves.groups.contains(&group) {
            return;
        }
        self.send_saves.groups.retain(|waiting| *waiting != group);
        let outcome = match result {
            Err(error) => Err(format!(
                "The file wasn't saved, so the message waits: {error}"
            )),
            Ok(_) if self.send_saves.groups.is_empty() => Ok(()),
            Ok(_) => return,
        };
        if outcome.is_err() {
            self.send_saves.groups.clear();
        }
        for session in std::mem::take(&mut self.send_saves.sessions) {
            self.tell_session(session, outcome.clone(), cx);
        }
    }

    /// Let the session's held message go, or keep it with why.
    fn tell_session(
        &mut self,
        session: EntityId,
        outcome: Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        let Some(view) = self.agent_list.read(cx).view_of(session) else {
            tracing::debug!(target: "orin::agents", "a session closed while its message waited");
            return;
        };
        view.update(cx, |view, cx| match &outcome {
            Ok(()) => view.saves_done(cx),
            Err(why) => view.saves_failed(why, cx),
        });
    }
}
