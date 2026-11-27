// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.127756
//+ Revised: 	2026/11/27 02:04:48.078780
// -----------------------------------------------------------------------------

//! The title bar: the logo, the project button, the command-center box, and the buttons that
//! show the regions, the accounts and Settings. It is the window's caption too: its empty space
//! moves the window, and on Windows the window buttons end it (`window_controls`).

use super::window_controls::{caption_inset, drag_space, window_controls};
use crate::shared::SharedAccess;
use crate::{
    assets::{self, Icon},
    controls::{hint, icon, measured},
    layout::{RowPadding, press_card, press_row},
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, App, Context, Div, Stateful, Window, div, img, prelude::*, rgb};
use orin_settings::Page;

/// The title bar's logo, in logical pixels: as tall as the bar allows with room for its hover box.
const LOGO_SIZE: f32 = 24.0;
const LOGO_BOX_HEIGHT: f32 = 28.0;
/// The space at either end of the bar, in logical pixels.
const TITLE_PADDING: f32 = 8.0;
const WELCOME_ID: &str = "open-welcome";
const CENTER_ID: &str = "command-center";
const CENTER_WIDTH: f32 = 420.0;
const CENTER_MIN_WIDTH: f32 = 160.0;
const CENTER_HEIGHT: f32 = 24.0;
const CENTER_RADIUS: f32 = 6.0;
const NO_PROJECT: &str = "Open a folder";
const CLOSES_FOLDER: &str = "Close the folder and show Welcome";
const CENTER_NO_PROJECT: &str = "Open a folder to start";

impl Workspace {
    /// Like VS Code's title bar: the logo (Welcome) and the project on the left, a command-center
    /// box in the middle, and the region toggles, accounts, Settings and window buttons on the right.
    pub(super) fn title_bar(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let controls = window_controls(window);
        theme::row()
            .h(theme::scaled(theme::TITLE_BAR_HEIGHT))
            .flex_shrink_0()
            .pl(theme::scaled(caption_inset() + TITLE_PADDING))
            .when(controls.is_none(), |bar| {
                bar.pr(theme::scaled(TITLE_PADDING))
            })
            .gap_1()
            .bg(rgb(theme::colors().panel))
            .border_b_1()
            .border_color(rgb(theme::colors().border))
            .child(self.title_left(cx))
            .child(self.command_center(cx))
            .child(self.title_buttons(window, cx))
            .children(controls)
            .into_any_element()
    }

    /// The logo, the project and the drag space beside them, at the bar's left.
    fn title_left(&self, cx: &Context<Self>) -> Div {
        theme::row()
            .flex_1()
            .min_w_0()
            .gap_1()
            .child(self.logo(cx))
            .child(self.project_button(cx))
            .child(drag_space("title-drag-left"))
    }

    fn logo(&self, cx: &Context<Self>) -> Stateful<Div> {
        let mascot = assets::mascot(self.device_pixels(theme::metric(LOGO_SIZE)));
        let logo = theme::row()
            .id(WELCOME_ID)
            .relative()
            .h(theme::scaled(LOGO_BOX_HEIGHT))
            .px_2()
            .gap_2()
            .rounded(theme::scaled(theme::RADIUS))
            .child(img(mascot).size(theme::scaled(LOGO_SIZE)))
            .child(div().text_color(rgb(theme::colors().text)).child("Orin"))
            .child(measured(WELCOME_ID, !self.closing(cx), &self.controls));
        if self.closing(cx) {
            return logo.opacity(theme::DISABLED_OPACITY);
        }
        let logo = logo.tooltip(hint(self.welcome_tooltip("Welcome", cx)));
        press_row(hovered(logo), RowPadding::TWO, cx, Self::show_welcome_press)
    }

    /// The open folder's name, or an invitation to open one.
    pub(super) fn project_name(&self, cx: &App) -> String {
        self.folder_name(cx).unwrap_or_else(|| NO_PROJECT.into())
    }

    pub(super) fn folder_name(&self, cx: &App) -> Option<String> {
        self.project_model
            .read(cx)
            .root()
            .map(orin_process::launch::native_path)
            .and_then(|root| {
                root.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            })
    }

    fn command_center(&self, cx: &Context<Self>) -> Stateful<Div> {
        let colors = theme::colors();
        let welcome_open = self.settings(cx).page == Some(Page::Welcome);
        let border = if welcome_open {
            colors.accent
        } else {
            colors.border
        };
        let name = div().overflow_hidden().whitespace_nowrap().child(
            self.folder_name(cx)
                .unwrap_or_else(|| CENTER_NO_PROJECT.into()),
        );
        let center = Self::command_center_box(border)
            .child(icon(Icon::Search, colors.muted))
            .child(name)
            .child(measured(CENTER_ID, !self.closing(cx), &self.controls));
        // While Orin quits both open nothing: dimmed, with no hover or tooltip offering a press.
        if self.closing(cx) {
            return center.opacity(theme::DISABLED_OPACITY);
        }
        let center = center.tooltip(hint(
            self.welcome_tooltip("Recent folders and ways to start", cx),
        ));
        press_card(hovered(center), cx, Self::show_welcome_press)
    }

    /// What a press that shows Welcome does: with a folder open it closes it first.
    fn welcome_tooltip(&self, welcome: &'static str, cx: &App) -> &'static str {
        if self.project_model.read(cx).project.is_some() {
            CLOSES_FOLDER
        } else {
            welcome
        }
    }

    fn command_center_box(border: u32) -> Stateful<Div> {
        let colors = theme::colors();
        theme::row()
            .id(CENTER_ID)
            .relative()
            .w(theme::scaled(CENTER_WIDTH))
            .min_w(theme::scaled(CENTER_MIN_WIDTH))
            .h(theme::scaled(CENTER_HEIGHT))
            .px_2()
            .gap_2()
            .justify_center()
            .rounded(theme::scaled(CENTER_RADIUS))
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(colors.background))
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(colors.muted))
    }

    /// What pressing the logo or the command center does.
    fn show_welcome_press(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_welcome(window, cx)
    }
}

/// A title-bar box, lit under the pointer.
fn hovered(element: Stateful<Div>) -> Stateful<Div> {
    element.hover(|style| style.bg(rgb(theme::colors().hover)))
}
