// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:46.444914
//+ Revised: 	2026/11/25 19:51:11.672727
// -----------------------------------------------------------------------------

//! The Recent section: folders opened before, each one click away.

use super::folder_name;
use crate::shared::SharedAccess;
use crate::{
    assets::Icon,
    controls::{Availability, ControlSpec, hint, icon, measured},
    layout::{RowPadding, press_row},
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, px, rgb};
use std::path::Path;

const ROW_HEIGHT: f32 = 28.0;
const NO_RECENT_FOLDERS: &str = "Folders you open appear here.";

/// A folder of the Recent list: its place in the list and its path.
#[derive(Clone, Copy)]
struct RecentFolder<'a> {
    index: usize,
    path: &'a Path,
}

impl Workspace {
    pub(super) fn recent_rows(&self, width: f32, cx: &Context<Self>) -> Vec<AnyElement> {
        if self.settings(cx).recent_projects.is_empty() {
            let note = div()
                .text_color(rgb(theme::colors().muted))
                .child(NO_RECENT_FOLDERS);
            return vec![note.into_any_element()];
        }
        self.settings(cx)
            .recent_projects
            .iter()
            .enumerate()
            .map(|(index, path)| self.recent_row(RecentFolder { index, path }, width, cx))
            .collect()
    }

    fn recent_row(&self, folder: RecentFolder, width: f32, cx: &Context<Self>) -> AnyElement {
        let RecentFolder { index, path } = folder;
        let id = format!("recent-{index}");
        let openable = Availability::from(self.can_open_project(cx));
        let row = recent_label(&id, path, width, openable)
            .tooltip(hint(self.recent_tooltip(path, cx)))
            .child(self.forget_button(index, path, cx))
            .child(measured(id, openable, &self.controls));
        // A row that can't open now neither looks nor acts clickable.
        if !openable.is_enabled() {
            return row.into_any_element();
        }
        let open = path.to_path_buf();
        let row = row.hover(|style| style.bg(rgb(theme::colors().hover)));
        press_row(row, RowPadding::ONE, cx, move |view, _, cx| {
            view.open_project(open.clone(), cx)
        })
        .into_any_element()
    }

    /// The folder's path, with why it can't be opened right now when it can't.
    fn recent_tooltip(&self, path: &Path, cx: &Context<Self>) -> String {
        match self.project_switch_blocked(cx) {
            Some(reason) => format!("{}: {reason}", path.display()),
            None => path.display().to_string(),
        }
    }

    fn forget_button(&self, index: usize, path: &Path, cx: &Context<Self>) -> AnyElement {
        let forget = path.to_path_buf();
        ControlSpec::new(format!("recent-remove-{index}"), &self.controls, cx)
            .single_press()
            .enabled(!self.closing(cx))
            .tooltip("Remove from Recent")
            .icon(Icon::Close, move |view, _, cx| {
                view.forget_recent(&forget, cx)
            })
    }
}

/// The folder's icon, its name, and the folder it is in.
fn recent_label(id: &str, path: &Path, width: f32, openable: Availability) -> Stateful<Div> {
    let (glyph, name) = recent_colors(openable);
    let parent = path
        .parent()
        .map(|parent| parent.display().to_string())
        .unwrap_or_default();
    theme::row()
        .id(SharedString::from(id.to_owned()))
        .relative()
        .w(px(width))
        .h(theme::scaled(ROW_HEIGHT))
        .gap_2()
        .px_1()
        .rounded(theme::scaled(theme::RADIUS))
        .child(icon(Icon::Folder, glyph))
        .child(recent_name(path, name))
        .child(theme::clipped(parent).text_color(rgb(theme::colors().muted)))
}

/// The icon and name colours: the usual ones for a folder that can open, muted otherwise.
fn recent_colors(openable: Availability) -> (u32, u32) {
    let colors = theme::colors();
    match openable {
        Availability::Enabled => (colors.walnut, colors.accent),
        Availability::Disabled => (colors.muted, colors.muted),
    }
}

fn recent_name(path: &Path, color: u32) -> Div {
    div()
        .flex_shrink_0()
        .text_color(rgb(color))
        .child(folder_name(path))
}
