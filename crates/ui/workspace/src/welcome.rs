// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 08:39:25.884327
//+ Revised: 	2026/11/27 01:40:53.652972
// -----------------------------------------------------------------------------

//! The Welcome page, like VS Code's: ways to start, recent folders, and a few first steps.
//!
//! It opens on a start without a project and from the Orin logo in the title bar.

mod recent;
mod start;
mod steps;

use super::{
    assets,
    controls::{Availability, measured, reveals_focus},
    theme,
    workspace::Workspace,
};
use crate::shared::SharedAccess;
use gpui::{AnyElement, Context, Div, Point, Window, div, img, prelude::*, px, rgb};
use orin_settings::Page;
use std::path::Path;

const PAGE_ID: &str = "welcome-page";
const MAX_WIDTH: f32 = 960.0;
const GAP: f32 = 48.0;
const PADDING_TOP: f32 = 56.0;
/// The space between the header and the columns, and between the left column's sections.
const HEADER_GAP: f32 = 40.0;
const SECTION_GAP: f32 = 32.0;
const MASCOT_SIZE: f32 = 64.0;
const NAME_SIZE: f32 = 30.0;
const TAGLINE_SIZE: f32 = 15.0;
const SECTION_TITLE_SIZE: f32 = 17.0;

impl Workspace {
    /// Show Welcome, closing the folder first if one is open. Not while Orin quits: the title
    /// bar stays pressable then, and the page would open under the closing shield.
    pub fn show_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.closing(cx) {
            return;
        }
        self.close_menu(window, cx);
        self.page_scrolls.welcome.set_offset(Point::default());
        if self.project_model.read(cx).project.is_some() {
            self.close_project(cx);
            return;
        }
        if self.settings(cx).page != Some(Page::Welcome) {
            self.leave_page(window, cx);
            self.shared.as_mut(cx).settings.page = Some(Page::Welcome);
            self.changed(cx);
        }
    }

    pub fn forget_recent(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.shared
            .as_mut(cx)
            .settings
            .recent_projects
            .retain(|recent| recent != path);
        tracing::info!(target: "orin::project", "folder removed from the recent list");
        self.changed(cx);
    }

    /// The page for a window `total` logical pixels wide.
    pub fn welcome_page(&self, total: f32, cx: &Context<Self>) -> AnyElement {
        // GPUI wraps text only inside widths known in pixels, so the columns are measured here.
        let inner = (total - theme::metric(2. * GAP))
            .min(theme::metric(MAX_WIDTH))
            .max(0.);
        let page = div()
            .id(PAGE_ID)
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .bg(rgb(theme::colors().background));
        reveals_focus(page, &self.page_scrolls.welcome)
            .child(self.welcome_content(inner, cx))
            .child(measured(PAGE_ID, Availability::Enabled, &self.controls))
            .into_any_element()
    }

    /// The header over the two columns, `inner` pixels wide.
    fn welcome_content(&self, inner: f32, cx: &Context<Self>) -> Div {
        theme::column()
            .w(px(inner))
            .mx_auto()
            .pt(theme::scaled(PADDING_TOP))
            .pb_8()
            .gap(theme::scaled(HEADER_GAP))
            .child(self.welcome_header())
            .child(self.welcome_columns(inner, cx))
    }

    fn welcome_header(&self) -> Div {
        let colors = theme::colors();
        let mascot = assets::mascot(self.device_pixels(theme::metric(MASCOT_SIZE)));
        let name = div()
            .text_size(theme::scaled(NAME_SIZE))
            .text_color(rgb(colors.text))
            .child("Orin");
        let tagline = div()
            .text_size(theme::scaled(TAGLINE_SIZE))
            .text_color(rgb(colors.muted))
            .child("Supervise your coding agents");
        theme::row()
            .gap_4()
            .child(img(mascot).size(theme::scaled(MASCOT_SIZE)))
            .child(theme::column().gap_1().child(name).child(tagline))
    }

    /// Start and Recent on the left, the first steps on the right, in `inner` pixels.
    fn welcome_columns(&self, inner: f32, cx: &Context<Self>) -> Div {
        let width = ((inner - theme::metric(GAP)) / 2.).max(0.);
        let column = || theme::column().w(px(width)).flex_shrink_0();
        let start = section("Start").children(self.start_links(cx));
        let recent = section("Recent").children(self.recent_rows(width, cx));
        let steps = section("Get started").children(self.get_started(width, cx));
        let left = column()
            .gap(theme::scaled(SECTION_GAP))
            .child(start)
            .child(recent);
        div()
            .flex()
            .gap(theme::scaled(GAP))
            .child(left)
            .child(column().child(steps))
    }
}

fn section(title: &'static str) -> Div {
    theme::column().gap_2().child(
        div()
            .pb_1()
            .text_size(theme::scaled(SECTION_TITLE_SIZE))
            .text_color(rgb(theme::colors().text))
            .child(title),
    )
}

fn folder_name(path: &Path) -> String {
    let native = orin_process::launch::native_path(path);
    native
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| native.display().to_string())
}
