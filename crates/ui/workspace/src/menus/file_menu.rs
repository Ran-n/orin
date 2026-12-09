/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.340356
+ Revised: 	2026/12/02 16:35:21.340356
*/

//! A file or folder row's right-click menu, in Files and Source Control, and the entry editor tabs
//! share: **Mention in agent message** puts `@path ` in the selected agent's message box. It is
//! greyed, saying "Start an agent first", while no agent session is open.

use super::entry::{Entry, Item};
use crate::{
    controls::Availability,
    layout::agent_mention::{START_AN_AGENT_FIRST, mention_of},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::Context;
use std::path::Path;

impl Workspace {
    /// The row menu's one entry.
    pub(super) fn file_row_entries(&self, path: &Path, cx: &Context<Self>) -> Vec<Entry> {
        let mut entries = vec![self.mention_entry(path, cx)];
        if self.is_conflicted(path, cx) {
            let target = path.to_path_buf();
            let item = Item::new(
                "file-resolve-conflicts",
                "Resolve conflicts with agent",
                move |view, window, cx| view.resolve_with_agent(Some(target.clone()), window, cx),
            )
            .enabled(Availability::from(!self.closing(cx)));
            entries.push(Entry::Item(item));
        }
        entries
    }

    /// Mention `path` (relative to the project) in the selected agent's message.
    pub(super) fn mention_entry(&self, path: &Path, cx: &Context<Self>) -> Entry {
        let mention = mention_of(path, None);
        let can = self.can_mention(cx);
        let item = Item::new(
            "file-mention",
            "Mention in agent message",
            move |view, window, cx| view.mention_in_agent(&mention, window, cx),
        )
        .enabled(Availability::from(can))
        .tooltip((!can).then_some(START_AN_AGENT_FIRST));
        Entry::Item(item)
    }
}
