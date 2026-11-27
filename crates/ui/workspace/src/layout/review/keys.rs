// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:53:55.603919
//+ Revised: 	2026/11/18 13:04:31.488901
// -----------------------------------------------------------------------------

//! Review shortcuts: Ctrl+Shift+G shows what the selected agent changed, Ctrl+Shift+E the
//! project's files. Either one leaves a page and brings the review back first.

use super::super::super::{ShowChanges, ShowFiles};
use crate::{regions::strategy, shared::SharedAccess, workspace::Workspace};
use gpui::{Context, Div, Window, prelude::*};
use orin_settings::ReviewTab;

impl Workspace {
    pub fn review_keys(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|view, _: &ShowChanges, window, cx| {
            view.show_tab_by_key(ReviewTab::Changes, window, cx)
        }))
        .on_action(cx.listener(|view, _: &ShowFiles, window, cx| {
            view.show_tab_by_key(ReviewTab::Files, window, cx)
        }))
    }

    fn show_tab_by_key(&mut self, tab: ReviewTab, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_page(window, cx);
        strategy(self.settings(cx).layout.kind).show_review(self, tab, cx);
    }

    /// Show `tab`, picked by hand (a click, a shortcut, a changed-file button): from now on this
    /// run, Changes no longer opens by itself.
    pub fn pick_review_tab(&mut self, tab: ReviewTab, cx: &mut Context<Self>) {
        self.show_review_tab(tab, cx);
        self.changed(cx);
    }
}
