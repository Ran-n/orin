/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 13:47:18.791172
+ Revised: 	2026/12/27 04:09:33.016968
*/

//! The title bar's buttons: the project button (folder · branch ▾) on the left, and on the right
//! one toggle per region the layout lets you hide, then Accounts (the account's avatar) and
//! Settings.

use super::window_controls::drag_space;
use crate::{
    assets::Icon,
    avatar::{Avatar, Face},
    controls::{ControlSpec, Emphasis},
    keymap,
    menus::{Menu, MenuPress},
    regions::{Toggle, strategy},
    shared::SharedAccess,
    texts::title_bar as texts,
    workspace::Workspace,
};
use gpui::{AnyElement, App, Context, Div, Window, prelude::*};
use orin_settings::{DocumentsState, RegionId, SettingsSection};

const PROJECT_ID: &str = "project-menu-button";
const ACCOUNTS_ID: &str = "open-accounts";
/// The avatar in the Accounts button, at the default text size.
const TITLE_AVATAR: f32 = 20.0;

/// Whether a region is on screen, as its toggle shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Visibility {
    Shown,
    Hidden,
}

/// What a region's toggle says: what pressing it does, and its shortcut when it has one.
fn toggle_tooltip(toggle: Toggle, visibility: Visibility, cx: &App) -> String {
    let does = match visibility {
        Visibility::Shown => toggle.hide.text(),
        Visibility::Hidden => toggle.show.text(),
    };
    match toggle.action {
        Some(action) => keymap::with_keys(does, action, cx),
        None => does.to_owned(),
    }
}

impl Workspace {
    /// The folder's name and, in a Git repository, its branch; opens the project menu.
    pub(super) fn project_button(&self, cx: &Context<Self>) -> AnyElement {
        let open = self.menu_is_open(&Menu::Project);
        ControlSpec::new(PROJECT_ID, &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(if open {
                Emphasis::Selected
            } else {
                Emphasis::Ghost
            })
            .tooltip(texts::project_menu())
            .text_icon(
                self.project_label(cx),
                Icon::ChevronDown,
                |view, window, cx| {
                    view.toggle_menu(MenuPress::new(Menu::Project, PROJECT_ID), window, cx)
                },
            )
    }

    /// The folder's name, with the branch after it when the folder is a Git repository.
    fn project_label(&self, cx: &Context<Self>) -> String {
        let name = self.project_name(cx);
        match self
            .project_model
            .read(cx)
            .git
            .as_ref()
            .and_then(|git| git.branch.as_ref())
        {
            Some(branch) => format!("{name} · {branch}"),
            None => name,
        }
    }

    pub(super) fn title_buttons(&self, window: &Window, cx: &Context<Self>) -> Div {
        let toggles = strategy(self.settings(cx).layout.kind).toggles();
        gpui::div()
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .gap_1()
            .child(drag_space("title-drag-right"))
            .children(
                toggles
                    .iter()
                    .map(|toggle| self.region_toggle(*toggle, window, cx)),
            )
            .child(self.accounts_button(cx))
            .child(self.settings_button(cx))
    }

    fn menu_is_open(&self, menu: &Menu) -> bool {
        self.menu
            .open
            .as_ref()
            .is_some_and(|open| &open.menu == menu)
    }

    /// Whether the region `id` is on screen, as its toggle shows it (pages hide every region).
    fn region_visible(&self, id: RegionId, window: &Window, cx: &App) -> bool {
        match id {
            RegionId::Terminal => self.terminal_drawn(window, cx),
            _ => self.region_drawn(id, window, cx),
        }
    }

    /// Whether `id` has something to show: the documents need one open.
    fn has_content(&self, id: RegionId, cx: &App) -> bool {
        id != RegionId::Documents
            || self.settings(cx).open_panels().documents == DocumentsState::Open
    }

    fn region_toggle(&self, toggle: Toggle, window: &Window, cx: &Context<Self>) -> AnyElement {
        let id = toggle.region;
        let visible = self.region_visible(id, window, cx) && self.settings(cx).page.is_none();
        let visibility = if visible {
            Visibility::Shown
        } else {
            Visibility::Hidden
        };
        ControlSpec::new(toggle.control, &self.controls, cx)
            .enabled(self.has_content(id, cx) && !self.closing(cx))
            .emphasis(match visibility {
                Visibility::Shown => Emphasis::Selected,
                Visibility::Hidden => Emphasis::Ghost,
            })
            .tooltip(toggle_tooltip(toggle, visibility, cx))
            .icon(toggle.icon, move |view, window, cx| {
                view.toggle_region(id, window, cx)
            })
    }

    /// Hide or show `id`, through the action its shortcut runs.
    fn toggle_region(&mut self, id: RegionId, window: &mut gpui::Window, cx: &mut Context<Self>) {
        match id {
            RegionId::Review => self.toggle_review(window, cx),
            RegionId::Conversation => self.toggle_wide_review(window, cx),
            RegionId::Terminal => self.toggle_terminal(window, cx),
            _ => self.toggle_side(id, window, cx),
        }
    }

    /// The Accounts button: the account's avatar (the person icon while signed out), named in its
    /// tooltip.
    fn accounts_button(&self, cx: &Context<Self>) -> AnyElement {
        let open = self.menu_is_open(&Menu::Account);
        let account = self.orin_account.read(cx);
        let tooltip = match account.shown_name() {
            Some(name) => texts::accounts_of(name),
            None => texts::accounts().to_owned(),
        };
        let face = account.face();
        let signed_out = matches!(face, Face::SignedOut);
        let avatar = Avatar {
            face,
            size: TITLE_AVATAR,
            scale: self.scale_factor,
            busy: account.picture_busy(),
        };
        let button = ControlSpec::new(ACCOUNTS_ID, &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(if open {
                Emphasis::Selected
            } else {
                Emphasis::Ghost
            })
            .tooltip(tooltip);
        let toggle = |view: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            view.toggle_menu(MenuPress::new(Menu::Account, ACCOUNTS_ID), window, cx)
        };
        // Signed out, the person icon as every other title bar button draws its icon.
        if signed_out {
            button.icon(Icon::Account, toggle)
        } else {
            button.element(avatar.into_element().into_any_element(), toggle)
        }
    }

    fn settings_button(&self, cx: &Context<Self>) -> AnyElement {
        let open = self.settings(cx).settings_section().is_some();
        ControlSpec::new("open-settings", &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(if open {
                Emphasis::Selected
            } else {
                Emphasis::Ghost
            })
            .tooltip(keymap::with_keys(
                orin_i18n::common::settings(),
                "open_settings",
                cx,
            ))
            .icon(Icon::Settings, |view, window, cx| {
                view.open_settings(SettingsSection::Appearance, window, cx)
            })
    }
}
