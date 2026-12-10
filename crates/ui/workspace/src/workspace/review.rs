/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:47.591288
+ Revised: 	2026/12/10 00:54:21.179037
*/

//! What the shell does for Accept and Reject, in Changes and on one change in a conversation: it
//! tells the agent's session a file was accepted, hands over the agent's edits still standing to
//! undo (unless an unsaved tab of the file stands in the way), and tells the conversation about
//! an undo.
//!
//! Doesn't own: the bars themselves (`changes/decision.rs`, `agent_layout/diff_decision.rs`) or
//! undoing on disk (`orin_project`).

use super::Workspace;
use crate::{
    agent_view::{AgentView, undo::ChangeUndo},
    changes::{AgentFile, ChangesEvent, SelectedAgent, unsaved_text},
};
use gpui::{App, Context, Entity, EntityId};
use std::path::{Path, PathBuf};

impl Workspace {
    /// The Changes tab's request about the selected agent's file.
    pub(super) fn changes_decision(&mut self, event: &ChangesEvent, cx: &mut Context<Self>) {
        match event {
            ChangesEvent::Open(path) => self.select_file(path.clone(), cx),
            ChangesEvent::ResolveConflicts => {
                self.resolve_conflicts(None, cx);
            }
            ChangesEvent::Accepted { session, reported } => {
                if let Some(view) = self.agent_view_of(*session, cx) {
                    view.update(cx, |view, cx| view.accepted(reported, cx));
                }
                self.sync_selected_agent(cx);
            }
            ChangesEvent::Undo(target) => self.hand_over_edits(target.clone(), cx),
            ChangesEvent::Undone {
                session,
                path,
                reported,
            } => {
                let shown = path.to_string_lossy().replace('\\', "/");
                if let Some(view) = self.agent_view_of(*session, cx) {
                    view.update(cx, |view, cx| {
                        view.rejected_file(reported, cx);
                        view.note_undone(&shown, cx);
                    });
                }
                self.sync_selected_agent(cx);
            }
        }
    }

    /// Reject was confirmed on one change in a conversation: hand the undo back to it, unless an
    /// unsaved tab holds the file.
    pub(super) fn undo_one_change(
        &mut self,
        session: EntityId,
        undo: ChangeUndo,
        cx: &mut Context<Self>,
    ) {
        let Some(view) = self.agent_view_of(session, cx) else {
            return;
        };
        let unsaved = self
            .in_project(&undo.reported, cx)
            .filter(|path| self.has_unsaved_edits(path, cx));
        view.update(cx, |view, cx| match unsaved {
            Some(path) => view.refuse_change(undo.key, unsaved_text(&path), cx),
            None => view.undo_change(undo.key, cx),
        });
    }

    /// `reported` as a path in the open project, read from its name alone: the undo itself
    /// checks the file on disk.
    fn in_project(&self, reported: &Path, cx: &App) -> Option<PathBuf> {
        if reported.is_relative() {
            return Some(reported.to_owned());
        }
        inside(reported, self.project_model.read(cx).root()?)
    }

    /// Give the Changes tab the agent's edits to the target's file, or say why they can't be
    /// undone now.
    fn hand_over_edits(&mut self, target: AgentFile, cx: &mut Context<Self>) {
        if self.has_unsaved_edits(&target.file.path, cx) {
            let note = unsaved_text(&target.file.path);
            self.changes
                .update(cx, |changes, cx| changes.refuse(note, cx));
            return;
        }
        let edits = self
            .agent_view_of(target.session, cx)
            .map(|view| view.read(cx).live_edits(&target.file.reported))
            .unwrap_or_default();
        self.changes
            .update(cx, |changes, cx| changes.undo(target, edits, cx));
    }

    /// Whether an editor group shows `path` with edits not saved yet.
    fn has_unsaved_edits(&self, path: &Path, cx: &App) -> bool {
        self.code_views().into_iter().any(|code| {
            let code = code.read(cx);
            code.open_file(cx).map(PathBuf::as_path) == Some(path)
                && code
                    .editor
                    .as_ref()
                    .is_some_and(|editor| editor.read(cx).dirty())
        })
    }

    /// The open session's view whose entity is `session`.
    fn agent_view_of(&self, session: EntityId, cx: &App) -> Option<Entity<AgentView>> {
        self.agent_list
            .read(cx)
            .agents
            .iter()
            .find(|tab| tab.view.entity_id() == session)
            .map(|tab| tab.view.clone())
    }
}

/// The selected agent as the Changes tab needs it: a file is revertible while an edit the agent
/// made to it wasn't rejected on its own in the conversation.
pub(super) fn selected_agent(session: EntityId, view: &AgentView) -> SelectedAgent {
    let snapshot = &view.snapshot;
    let changed = &snapshot.changed_files;
    SelectedAgent {
        session,
        changed_files: changed.clone(),
        reviewed: snapshot.reviewed_files.clone(),
        revertible: changed
            .iter()
            .filter(|path| !view.live_edits(path).is_empty())
            .cloned()
            .collect(),
        working: changed
            .iter()
            .filter(|path| view.busy_with(path))
            .cloned()
            .collect::<Vec<PathBuf>>(),
    }
}

/// `reported`, a full path, as a path inside `root`.
fn inside(reported: &Path, root: &Path) -> Option<PathBuf> {
    let inside = plain(reported).strip_prefix(plain(root)).ok()?;
    Some(inside.to_owned())
}

/// `path` without Windows' `\\?\` prefix for a drive path, which a canonical project root carries
/// and a path an agent reports may not; a `\\?\UNC\` path keeps it, as it names a share.
fn plain(path: &Path) -> &Path {
    path.to_str()
        .and_then(|text| text.strip_prefix(r"\\?\"))
        .filter(|rest| !rest.starts_with(r"UNC\"))
        .map_or(path, Path::new)
}

#[cfg(test)]
mod tests {
    use super::plain;
    use std::path::Path;

    #[test]
    fn unit_a_canonical_drive_path_matches_the_plain_one() {
        assert_eq!(
            plain(Path::new(r"\\?\D:\work\app")),
            Path::new(r"D:\work\app")
        );
        assert_eq!(plain(Path::new(r"D:\work\app")), Path::new(r"D:\work\app"));
        assert_eq!(
            plain(Path::new(r"\\?\UNC\server\share")),
            Path::new(r"\\?\UNC\server\share")
        );
    }

    /// Windows paths: elsewhere `\\?\` and `C:` mean nothing to `Path`.
    #[cfg(windows)]
    #[test]
    fn regression_a_reported_path_is_found_under_a_canonical_root() {
        use super::inside;
        use std::path::PathBuf;
        // As the agent fixture reports it, under the root as the project holds it: the unsaved
        // tab check never matched, and Reject undid a change under a tab's unsaved edits.
        let reported = Path::new(r"C:\Users\Public\orin-tests\.tmp1\fixture\src/main.rs");
        let root = Path::new(r"\\?\C:\Users\Public\orin-tests\.tmp1\fixture");
        let found = inside(reported, root);
        assert_eq!(found, Some(PathBuf::from("src/main.rs")));
        assert_eq!(found.as_deref(), Some(Path::new(r"src\main.rs")));
    }
}
