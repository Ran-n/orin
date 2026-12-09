/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.968157
+ Revised: 	2026/12/02 16:35:20.968157
*/

//! Resolve with agent above the Changes list: drawn while any project file is in conflict, it
//! asks the window to send the conflicts to an agent.
//!
//! Doesn't own: the sending (`orin-ui-workspace` `layout/conflict_resolve.rs`).

use super::{ChangesEvent, ChangesView};
use crate::{controls::ControlSpec, shared::SharedAccess};
use gpui::{AnyElement, Context};
use orin_project::FileStatus;

impl ChangesView {
    /// Resolve with agent, while any project file is in conflict.
    pub(super) fn resolve_button(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let git = self.project.read(cx).git.as_ref()?;
        let conflicts = git
            .files
            .values()
            .any(|status| *status == FileStatus::Conflict);
        conflicts.then(|| {
            ControlSpec::new("changes-resolve-conflicts", &self.controls, cx)
                .enabled(!self.closing(cx))
                .tooltip("Ask the agent to resolve the merge conflicts")
                .text("Resolve with agent", |_, _, cx| {
                    cx.emit(ChangesEvent::ResolveConflicts)
                })
        })
    }
}
