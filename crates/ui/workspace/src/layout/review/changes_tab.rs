// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:53:55.528995
//+ Revised: 	2026/11/24 07:50:38.609773
// -----------------------------------------------------------------------------

//! The Changes tab: its name, and a badge with how many files the selected agent changed.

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
use gpui::{AnyElement, Context, Div, div, prelude::*, rgb};
use orin_settings::ReviewTab;

const CHANGES_TAB_ID: &str = "review-tab-changes";
const BADGE_RADIUS: f32 = 8.0;

/// How many files the selected agent changed, beside the Changes tab's name.
fn badge(count: usize) -> Div {
    let colors = theme::colors();
    div()
        .flex_shrink_0()
        .px_1()
        .rounded(theme::scaled(BADGE_RADIUS))
        .bg(rgb(colors.active))
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(colors.text))
        .child(count.to_string())
}

impl Workspace {
    pub(super) fn changes_tab(&self, room: HeaderRoom, cx: &Context<Self>) -> AnyElement {
        let open = TabState::from(self.open_review_tab(cx) == ReviewTab::Changes);
        let count = self.changes.read(cx).count(cx);
        let tab = tab_box(CHANGES_TAB_ID, open)
            .flex_shrink_0()
            .pr_3()
            .tooltip(hint(keymap::with_keys(
                "What the selected agent changed",
                "show_changes",
                cx,
            )))
            .child(icon(Icon::GitBranch, theme::colors().muted))
            .when(room == HeaderRoom::Full, |tab| {
                tab.child(tab_name("Changes".into(), open))
            })
            .children((count > 0).then(|| badge(count)))
            .child(measured(CHANGES_TAB_ID, !self.closing(cx), &self.controls));
        press_row(tab, PLAIN_TAB_PADDING, cx, |view, _, cx| {
            view.pick_review_tab(ReviewTab::Changes, cx)
        })
        .into_any_element()
    }
}
