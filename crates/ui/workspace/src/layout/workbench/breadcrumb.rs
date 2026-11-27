// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:25.131170
//+ Revised: 	2026/11/21 19:21:53.328437
// -----------------------------------------------------------------------------

//! The row under a group's tabs: project › folders › file, with the Markdown preview toggle at
//! its right, as VS Code shows it.

use super::super::review::toggles::{MarkdownShows, preview_look, preview_tooltip};
use crate::{
    assets::Icon,
    code_view::CodeView,
    controls::{ControlSpec, icon},
    shared::SharedAccess,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, SharedString, div, prelude::*, rgb};

const BREADCRUMB_HEIGHT: f32 = 22.0;

impl Workspace {
    pub(super) fn breadcrumb(&self, group: usize, cx: &Context<Self>) -> AnyElement {
        let code = self.code_view_for(group).read(cx);
        theme::row()
            .id(SharedString::from(code.control_id("editor-breadcrumb")))
            .flex_shrink_0()
            .h(theme::scaled(BREADCRUMB_HEIGHT))
            .px_3()
            .gap_1()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().muted))
            .children(self.crumbs(group, cx))
            .child(div().flex_1())
            .children(
                code.can_preview_markdown(cx)
                    .then(|| self.group_preview_toggle(group, cx)),
            )
            .into_any_element()
    }

    /// The project's name, then the open file's path, each part after a chevron; the last part is
    /// the brightest.
    fn crumbs(&self, group: usize, cx: &Context<Self>) -> Vec<AnyElement> {
        let colors = theme::colors();
        let parts = self.crumb_parts(group, cx);
        let last = parts.len() - 1;
        let mut crumbs = Vec::new();
        for (index, part) in parts.into_iter().enumerate() {
            if index > 0 {
                crumbs.push(icon(Icon::ChevronRight, colors.faint).into_any_element());
            }
            let color = if index == last {
                colors.soft_text
            } else {
                colors.muted
            };
            crumbs.push(crumb(part, color));
        }
        crumbs
    }

    /// The project's name, then the open file's path, one string per part.
    fn crumb_parts(&self, group: usize, cx: &Context<Self>) -> Vec<String> {
        let mut parts = vec![self.project_name(cx)];
        if let Some(path) = self.settings(cx).document_file(group) {
            parts.extend(path.iter().map(|part| part.to_string_lossy().into_owned()));
        }
        parts
    }

    /// Switches the group's Markdown file between its source and its rendered form.
    fn group_preview_toggle(&self, group: usize, cx: &Context<Self>) -> AnyElement {
        let code = self.code_view_for(group);
        let shows = MarkdownShows::of(code.read(cx), cx);
        let (emphasis, glyph) = preview_look(shows);
        ControlSpec::new(
            code.read(cx).control_id("markdown-preview-toggle"),
            &self.controls,
            cx,
        )
        .enabled(!self.closing(cx))
        .emphasis(emphasis)
        .tooltip(preview_tooltip(shows, cx))
        .icon(glyph, move |view, _, cx| {
            view.code_view_for(group)
                .clone()
                .update(cx, CodeView::toggle_markdown_preview)
        })
    }
}

/// One part of the path, in `color`.
fn crumb(part: String, color: u32) -> AnyElement {
    div()
        .flex_shrink_0()
        .text_color(rgb(color))
        .child(part)
        .into_any_element()
}
