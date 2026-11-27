// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:18.724515
//+ Revised: 	2026/11/26 10:09:45.281620
// -----------------------------------------------------------------------------

//! The review region: the listings, Changes and Files, as tabs, the open tab's actions, and the
//! button that gives the review the conversation's width while no documents beside it take it.
//! Documents opened from either are in a region of their own (`documents.rs`).

mod changes_tab;
mod keys;
mod tabs;
pub(in crate::layout) mod toggles;

use super::{empty_hint, primary_action};
use crate::{
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    keymap,
    regions::RegionParts,
    shared::SharedAccess,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, div, prelude::*};
use orin_settings::ReviewTab;
use toggles::{ReviewWidth, wide_emphasis, wide_tooltip};

/// Below this review width the header is compact: Changes and Files show only their icons (their
/// tooltips name them), so the header's buttons keep their room.
const COMPACT_HEADER_BELOW: f32 = 340.0;
const CHOOSE_A_FOLDER: &str = "Choose the folder your agents will work in.";

/// How much room the review's header has: compact below `COMPACT_HEADER_BELOW`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeaderRoom {
    Compact,
    Full,
}

impl HeaderRoom {
    /// The room a review `width` logical pixels wide leaves its header.
    fn for_width(width: f32) -> Self {
        if width < theme::metric(COMPACT_HEADER_BELOW) {
            Self::Compact
        } else {
            Self::Full
        }
    }
}

impl Workspace {
    /// The review, `width` logical pixels wide.
    pub fn review_parts(&self, width: f32, cx: &Context<Self>) -> RegionParts {
        let tab = self.open_review_tab(cx);
        let body = match tab {
            ReviewTab::Changes => self.changes.clone().into_any_element(),
            ReviewTab::Files => self.explorer_pane(cx),
        };
        RegionParts {
            header: self.review_header(tab, width, cx),
            body,
            panel_ground: tab == ReviewTab::Files,
        }
    }

    /// The review's header: its tabs, the open tab's actions, then the wide toggle unless the
    /// documents have it.
    fn review_header(&self, tab: ReviewTab, width: f32, cx: &Context<Self>) -> Vec<AnyElement> {
        let room = HeaderRoom::for_width(width);
        let mut header = vec![self.changes_tab(room, cx), self.files_tab(room, cx)];
        header.push(div().flex_1().into_any_element());
        header.extend((tab == ReviewTab::Files).then(|| self.refresh_button(cx)));
        header.extend((!self.documents_shown(cx)).then(|| self.wide_review_button(cx)));
        header
    }

    pub fn refresh_button(&self, cx: &Context<Self>) -> AnyElement {
        let model = self.project_model.read(cx);
        ControlSpec::new("refresh-project", &self.controls, cx)
            .enabled(model.project.is_some() && !self.closing(cx) && !model.loading)
            .emphasis(Emphasis::Ghost)
            .tooltip(keymap::with_keys("Refresh", "refresh_project", cx))
            .icon(Icon::Refresh, |view, _, cx| view.refresh_project(cx))
    }

    pub(super) fn wide_review_button(&self, cx: &Context<Self>) -> AnyElement {
        let wide = self
            .settings(cx)
            .layout
            .review_pane()
            .is_some_and(|pane| pane.review_wide);
        let width = if wide {
            ReviewWidth::Wide
        } else {
            ReviewWidth::Beside
        };
        ControlSpec::new("review-wide", &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(wide_emphasis(width))
            .tooltip(wide_tooltip(width, cx))
            .icon(Icon::Maximize, |view, window, cx| {
                view.toggle_wide_review(window, cx)
            })
    }

    /// The project tree, or an invitation to open a folder while none is open.
    pub fn explorer_pane(&self, cx: &Context<Self>) -> AnyElement {
        if self.project_model.read(cx).project.is_some() {
            return self.explorer.clone().into_any_element();
        }
        let open = ControlSpec::new("explorer-open-project", &self.controls, cx)
            .single_press()
            .enabled(self.can_open_project(cx));
        theme::column()
            .child(primary_action(
                open,
                Icon::OpenFolder,
                "Open project",
                |view, window, cx| view.pick_project(window, cx),
            ))
            .child(empty_hint(CHOOSE_A_FOLDER))
            .into_any_element()
    }
}
