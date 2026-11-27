// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:40.348341
//+ Revised: 	2026/11/24 07:50:38.847174
// -----------------------------------------------------------------------------

//! The review region's listing tabs: which one is open, and Files (Changes is in
//! `changes_tab.rs`). The open tab has the editor's ground and an accent line on top.

use super::super::tab_look::{PLAIN_TAB_PADDING, TabState, tab_box, tab_name};
use super::{super::press_row, HeaderRoom};
use crate::{
    assets::Icon,
    controls::{hint, icon, measured},
    keymap,
    shared::SharedAccess,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, App, Context, prelude::*};
use orin_settings::ReviewTab;

const FILES_TAB_ID: &str = "review-tab-files";

impl Workspace {
    /// The open tab: Changes while the selected agent changed files and no tab was picked by hand
    /// this run; otherwise the remembered tab.
    pub fn open_review_tab(&self, cx: &App) -> ReviewTab {
        if !self.shared.read(cx).review_tab_picked && self.changes.read(cx).count(cx) > 0 {
            return ReviewTab::Changes;
        }
        self.settings(cx)
            .layout
            .review_pane()
            .map_or(ReviewTab::Files, |pane| pane.review_tab)
    }

    pub(super) fn files_tab(&self, room: HeaderRoom, cx: &Context<Self>) -> AnyElement {
        let open = TabState::from(self.open_review_tab(cx) == ReviewTab::Files);
        let tab = tab_box(FILES_TAB_ID, open)
            .flex_shrink_0()
            .pr_3()
            .tooltip(hint(keymap::with_keys(
                "The project's files",
                "show_files",
                cx,
            )))
            .child(icon(Icon::Files, theme::colors().muted))
            .when(room == HeaderRoom::Full, |tab| {
                tab.child(tab_name("Files".into(), open))
            })
            .child(measured(FILES_TAB_ID, !self.closing(cx), &self.controls));
        press_row(tab, PLAIN_TAB_PADDING, cx, |view, _, cx| {
            view.pick_review_tab(ReviewTab::Files, cx)
        })
        .into_any_element()
    }
}
