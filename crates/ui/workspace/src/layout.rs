/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:28:14.881191
+ Revised: 	2026/12/23 17:25:55.430874
*/

//! Window framing: title bar, the layout's regions (or a page), and the status bar.

mod agent_keys;
pub(crate) mod agent_mention;
mod banners;
mod composer_keys;
mod conflict_resolve;
mod documents;
mod history_button;
mod mission_tabs;
mod open_document;
mod press;
mod project_strip;
mod regions;
mod review;
mod sidebar;
mod status_bar;
mod tab_keys;
mod tab_look;
pub(crate) mod tab_strip;
mod tiles_grid;
mod title_bar;
mod title_buttons;
mod window_controls;
pub use window_controls::{
    OWN_CAPTION, TRAFFIC_LIGHT_X, TRAFFIC_LIGHT_Y, caption_inset, drag_space, window_controls,
};
mod window_title;
mod workbench;

pub use crate::widgets::{empty_hint, header_title, primary_action};
pub use history_button::{MISSION_HISTORY_ID, WORKBENCH_HISTORY_ID};
pub use mission_tabs::{MISSION_NEW_AGENT_ID, MissionState};
pub use press::{RowPadding, agent_tab_menu, press_card, press_row};
pub use regions::{NEW_AGENT_ID, NEW_AGENT_VIEW_ID};
use tab_keys::typing_in_terminal;
pub use tab_strip::TabStrips;
pub use workbench::ConversationTabs;

use super::{
    DefaultTextSize, LargerText, OpenProject, OpenSettings, Quit, RefreshProject, ResetLayout,
    ShowWelcome, SmallerText, ToggleAgents, ToggleMarkdownPreview, ToggleReview, ToggleTerminal,
    ToggleWideReview, theme, workspace::Workspace,
};
use crate::{
    code_view::CodeView,
    controls::tab_moves_focus,
    regions::{page_width, strategy},
    shared::SharedAccess,
};
use gpui::{
    Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, Stateful, Window, div, prelude::*,
    rgb,
};
use orin_settings::{Page, SettingsSection};

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Read before the controls of the last frame are forgotten.
        self.follow_menu_anchor(cx);
        self.close_vanished_menu(window, cx);
        self.controls.borrow_mut().clear();
        self.scale_factor = window.scale_factor();
        self.sync_window_title(window, cx);
        self.note_composer_focus(window, cx);
        self.rest_while_closing(window, cx);
        self.note_layout_busy(cx);
        theme::apply(&self.settings(cx).appearance);
        // GPUI spacing helpers are in rems, so the whole layout follows the chosen text size.
        window.set_rem_size(theme::scaled(theme::REM));
        let root = theme::column()
            .relative()
            .size_full()
            .bg(rgb(theme::colors().background))
            .text_color(rgb(theme::colors().text))
            .font_family(theme::interface_font())
            .text_size(theme::scaled(theme::TEXT_SIZE));
        // While Orin quits no key acts: the handlers are left off, so a shortcut finds nothing.
        let root = if self.closing(cx) {
            root
        } else {
            tab_moves_focus(Self::with_handlers(root, cx))
        };
        root.child(self.title_bar(window, cx))
            .child(self.body(window, cx))
            .children(self.menu_overlay(window, cx))
    }
}

/// The window's size in logical pixels, which an open menu stays inside.
pub(crate) fn page_size(window: &Window) -> gpui::Size<f32> {
    let height = f32::from(window.viewport_size().height).max(0.);
    gpui::size(page_width(window), height)
}

/// The shield's id, also its debug selector.
const SHIELD_ID: &str = "closing-shield";

/// Over everything under the title bar while Orin quits: a press reaches nothing under it. The
/// title bar stays free, so the window still moves, minimises and maximises; its own buttons
/// are disabled then.
fn input_shield() -> Stateful<Div> {
    div()
        .id(SHIELD_ID)
        .debug_selector(|| SHIELD_ID.to_owned())
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
}

impl Workspace {
    /// Once Orin quits the window takes no more input: nothing typed then would be kept or
    /// finished. A menu left open goes, so does a drag held then, and the keyboard goes to the
    /// window, which has nothing to type into.
    fn rest_while_closing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.closing(cx) {
            return;
        }
        if self.menu.open.take().is_some() {
            self.show_open_menu(None, cx);
        }
        self.drop_pointer_drag();
        if !self.focus.is_focused(window) {
            window.focus(&self.focus);
        }
    }

    /// Everything under the title bar. It, not the window, tracks the workspace's focus: a focus
    /// handle claims every press over it (`prevent_default`), and gpui hands a claimed press on
    /// the caption back to Windows as handled, so Windows would never move the window. For the
    /// same reason the closing shield covers it and not the title bar.
    fn body(&self, window: &Window, cx: &Context<Self>) -> Div {
        theme::column()
            .relative()
            .flex_1()
            .w_full()
            .track_focus(&self.focus)
            .children(self.error_banner(cx))
            .children(self.recovery_banner(cx))
            .children(
                self.update_bar
                    .read(cx)
                    .visible()
                    .then(|| self.update_bar.clone()),
            )
            .child(self.page(page_width(window), cx))
            .child(self.status_bar(window, cx))
            .children(self.closing(cx).then(input_shield))
    }

    /// The window's keyboard and pointer handlers, all on the root.
    fn with_handlers(root: Div, cx: &mut Context<Self>) -> Div {
        let root = Self::agent_keys(Self::actions(root, cx), cx);
        let root = Self::mention_keys(Self::review_keys(root, cx), cx);
        Self::pointer_drags(Self::tab_keys(Self::editor_keys(root, cx), cx), cx)
    }

    /// What each menu and keyboard action does: one line per action.
    fn actions(root: Div, cx: &mut Context<Self>) -> Div {
        Self::text_actions(Self::window_actions(root, cx), cx)
    }

    /// The actions that open, close and size the window's regions and projects.
    fn window_actions(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|view, _: &Quit, window, cx| {
            view.begin_shutdown("quit from the menu", window, cx)
        }))
        .on_action(cx.listener(|view, _: &OpenProject, window, cx| view.pick_project(window, cx)))
        .on_action(cx.listener(|view, _: &RefreshProject, _, cx| view.refresh_project(cx)))
        .on_action(
            cx.listener(|view, _: &ToggleTerminal, window, cx| view.toggle_terminal(window, cx)),
        )
        .on_action(cx.listener(|view, _: &ToggleAgents, window, cx| view.toggle_agents(window, cx)))
        .on_action(cx.listener(|view, _: &ToggleReview, window, cx| view.toggle_review(window, cx)))
        .on_action(
            cx.listener(|view, _: &ToggleWideReview, window, cx| {
                view.toggle_wide_review(window, cx)
            }),
        )
    }

    /// The actions for the text size, the Welcome and Settings pages, and the editor's preview.
    fn text_actions(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|view, _: &LargerText, _, cx| view.step_text_size(1., cx)))
            .on_action(cx.listener(|view, _: &SmallerText, _, cx| view.step_text_size(-1., cx)))
            .on_action(cx.listener(|view, _: &DefaultTextSize, _, cx| view.default_text_size(cx)))
            .on_action(
                cx.listener(|view, _: &ShowWelcome, window, cx| view.show_welcome(window, cx)),
            )
            .on_action(cx.listener(|view, _: &OpenSettings, window, cx| {
                view.open_settings(SettingsSection::Appearance, window, cx)
            }))
            .on_action(cx.listener(|view, _: &ResetLayout, _, cx| view.reset_layout(cx)))
            .on_action(cx.listener(|view, _: &ToggleMarkdownPreview, window, cx| {
                view.toggle_shown_preview(window, cx)
            }))
    }

    /// Preview the file on screen, or go back to its source. The shell pastes with the same key,
    /// so while it has the keyboard it keeps it.
    fn toggle_shown_preview(&self, window: &Window, cx: &mut Context<Self>) {
        if typing_in_terminal(window) || !self.file_on_screen(window, cx) {
            return cx.propagate();
        }
        let code = self.active_code(cx).clone();
        code.update(cx, CodeView::toggle_markdown_preview);
    }

    /// Region moves and divider drags follow the pointer anywhere in the window.
    fn pointer_drags(root: Div, cx: &mut Context<Self>) -> Div {
        root.capture_any_mouse_down(
            cx.listener(|view, event: &MouseDownEvent, _, cx| view.screen_repeat_press(event, cx)),
        )
        .on_mouse_move(
            cx.listener(|view, event: &MouseMoveEvent, _, cx| view.follow_pointer(event, cx)),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|view, _, _, cx| view.end_pointer_drag(cx)),
        )
        // A button released outside the window ends the drag too.
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|view, _, _, cx| view.end_pointer_drag(cx)),
        )
    }

    /// Whatever page is open, or the layout's regions, in the `width` the window gives.
    fn page(&self, width: f32, cx: &Context<Self>) -> Div {
        let body = match self.settings(cx).page {
            Some(Page::Settings(_)) => self.settings_page.clone().into_any_element(),
            Some(Page::Welcome) => self.welcome_page(width, cx),
            None => strategy(self.settings(cx).layout.kind).body(self, width, cx),
        };
        div().flex().flex_1().min_h_0().w_full().child(body)
    }

    /// Device-pixel size for an image shown at `logical` pixels, so it is never resampled by the GPU.
    pub fn device_pixels(&self, logical: f32) -> u32 {
        (logical * self.scale_factor).round() as u32
    }
}
