// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:00:45.759862
//+ Revised: 	2026/11/24 07:50:37.878155
// -----------------------------------------------------------------------------

//! The documents region: a tab per open file or diff, the shown one's actions, and the document
//! itself. It is apart from the review's listings, so picking Changes or Files never hides a
//! document, and opening a document never hides a listing.

use super::{
    empty_hint,
    review::toggles::{MarkdownShows, preview_look, preview_tooltip},
    tab_strip::{DOCUMENT_TABS, StripTab},
};
use crate::{
    assets::Icon,
    code_view::CodeView,
    controls::{ControlSpec, Emphasis},
    menus::{Menu, MenuPress},
    regions::RegionParts,
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{AnyElement, App, Context, prelude::*};

const EDITOR_ACTIONS_ID: &str = "editor-actions";
const NO_DOCUMENT: &str = "Choose a tab, or open a file from Files.";

impl Workspace {
    /// Whether the documents have a region on screen here: one is open and they aren't hidden.
    pub(super) fn documents_shown(&self, cx: &App) -> bool {
        let settings = self.settings(cx);
        settings
            .layout
            .review_pane()
            .is_some_and(|pane| pane.documents_shown(self.settings(cx).open_panels()))
    }

    pub(super) fn documents_parts(&self, cx: &Context<Self>) -> RegionParts {
        let tabs = self.document_tabs(cx);
        let mut header = vec![self.tab_strips.documents.row(DOCUMENT_TABS, tabs)];
        header.extend(self.preview_action(cx));
        header.push(self.editor_more_button(cx));
        header.push(self.wide_review_button(cx));
        let body = if self.document_open(cx) {
            self.active_code(cx).clone().into_any_element()
        } else {
            empty_hint(NO_DOCUMENT)
        };
        RegionParts {
            header,
            body,
            panel_ground: false,
        }
    }

    /// Whether the active group has a file or diff shown.
    fn document_open(&self, cx: &App) -> bool {
        let group = self.active_group(cx);
        self.settings(cx).document_file(group).is_some()
    }

    /// A tab per open file or diff, the same tabs Workbench's editor has: both groups' while it
    /// is split, so a file opened there is never out of reach here.
    fn document_tabs(&self, cx: &Context<Self>) -> Vec<StripTab> {
        let mut tabs = self.group_document_tabs(0, cx);
        tabs.extend(self.group_document_tabs(1, cx));
        tabs
    }

    /// `group`'s tabs. A file saved open by a version without tabs gets one too.
    fn group_document_tabs(&self, group: usize, cx: &Context<Self>) -> Vec<StripTab> {
        let settings = self.settings(cx);
        let tabs = &settings.layout.workbench.groups.tabs[group];
        let untabbed = settings
            .document_file(group)
            .filter(|open| !tabs.contains(open));
        tabs.iter()
            .chain(untabbed)
            .map(|path| self.editor_tab(group, path, cx))
            .collect()
    }

    /// The editor's … menu: Save, Undo, Redo, Reload.
    fn editor_more_button(&self, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new(EDITOR_ACTIONS_ID, &self.controls, cx)
            .enabled(self.document_open(cx) && !self.closing(cx))
            .emphasis(Emphasis::Ghost)
            .tooltip("Editor actions")
            .icon(Icon::More, |view, window, cx| {
                view.toggle_menu(MenuPress::new(Menu::Editor, EDITOR_ACTIONS_ID), window, cx)
            })
    }

    /// The preview toggle, while the open file is Markdown.
    fn preview_action(&self, cx: &Context<Self>) -> Option<AnyElement> {
        self.active_code(cx)
            .read(cx)
            .can_preview_markdown(cx)
            .then(|| self.preview_toggle(cx))
    }

    /// Switches a Markdown file between its source and its rendered form.
    fn preview_toggle(&self, cx: &Context<Self>) -> AnyElement {
        let shows = MarkdownShows::of(self.active_code(cx).read(cx), cx);
        let (emphasis, glyph) = preview_look(shows);
        ControlSpec::new("markdown-preview-toggle", &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(emphasis)
            .tooltip(preview_tooltip(shows, cx))
            .icon(glyph, |view, _, cx| {
                view.active_code(cx)
                    .clone()
                    .update(cx, CodeView::toggle_markdown_preview)
            })
    }
}
