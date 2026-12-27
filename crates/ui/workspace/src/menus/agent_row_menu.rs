/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.311025
+ Revised: 	2026/12/27 04:09:34.506961
*/

//! An agent session's right-click menu, on its row in the agents list or on its tab: Rename turns
//! its title into a field in place, Mark as unread flags it to come back to (greyed while it
//! already is), and Close does what its × does. Close is greyed while the
//! session's box holds an unsent message, as × is.

use super::entry::{Entry, Item};
use crate::{
    controls::Availability, shared::SharedAccess, shell_data::RenameSpot, texts::menus as texts,
    workspace::Workspace,
};
use gpui::Context;

/// Rename the session at `session`, its field drawn in `spot`.
fn rename_entry(session: usize, spot: RenameSpot, availability: Availability) -> Entry {
    let rename = Item::new(
        "agent-row-rename",
        texts::rename(),
        move |view, window, cx| {
            view.agent_list.update(cx, |list, cx| {
                list.start_rename((session, spot), window, cx)
            })
        },
    );
    Entry::Item(rename.enabled(availability))
}

/// Mark the session at `session` unread, even while it is shown.
fn unread_entry(session: usize, availability: Availability) -> Entry {
    let mark = Item::new(
        "agent-row-unread",
        texts::mark_unread(),
        move |view, _, cx| {
            view.agent_list
                .update(cx, |list, cx| list.mark_unread(session, cx))
        },
    );
    Entry::Item(mark.enabled(availability))
}

/// Close the session at `session`, refused while its box holds an unsent message.
fn close_entry(session: usize, availability: Availability) -> Entry {
    let close = Item::new(
        "agent-row-close",
        orin_i18n::common::close(),
        move |view, _, cx| {
            view.agent_list
                .update(cx, |list, cx| list.close(session, cx))
        },
    );
    Entry::Item(close.enabled(availability))
}

impl Workspace {
    /// `None` once the session is gone.
    pub(super) fn agent_row_entries(
        &self,
        session: usize,
        spot: RenameSpot,
        cx: &Context<Self>,
    ) -> Option<Vec<Entry>> {
        let list = self.agent_list.read(cx);
        let tab = list.agents.get(session)?;
        let draft = tab.view.read(cx).has_draft(cx);
        let closing = self.closing(cx);
        Some(vec![
            rename_entry(session, spot, Availability::from(!closing)),
            unread_entry(session, Availability::from(!list.is_unread(session))),
            Entry::Separator,
            close_entry(session, Availability::from(!closing && !draft)),
        ])
    }
}
