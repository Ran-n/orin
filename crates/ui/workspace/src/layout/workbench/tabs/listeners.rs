// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:04:29.457968
//+ Revised: 	2026/11/24 07:50:50.102216
// -----------------------------------------------------------------------------

//! The presses on a file's tab: a left press focuses the group and shows the file, and a right
//! press opens the tab's menu.

use super::FileTab;
use crate::{
    layout::{press_row, tab_look::TAB_PADDING},
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{App, Context, Div, MouseButton, MouseDownEvent, Stateful, Window, prelude::*};
use std::path::{Path, PathBuf};

/// The press that focuses the group and shows the tab's file.
fn select_tab(
    group: usize,
    target: PathBuf,
) -> impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static {
    move |view, _, cx| {
        view.focus_group(group, cx);
        if view.settings(cx).document_file(group) != Some(&target) {
            view.open_in_group(group, target.clone(), cx);
        } else if group == 0 {
            view.conversation_tabs.showing = false;
        }
        cx.notify();
    }
}

/// The press that opens the tab's menu, hanging from the tab itself.
fn menu_tab_listener(
    group: usize,
    path: &Path,
    anchor: String,
    cx: &Context<Workspace>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let menu = Menu::Tab {
        group,
        path: path.to_path_buf(),
    };
    cx.listener(move |view, _: &MouseDownEvent, window, cx| {
        cx.stop_propagation();
        view.toggle_menu(MenuPress::new(menu.clone(), &anchor), window, cx);
    })
}

/// The presses on a tab: a left press shows its file, a right press opens its menu.
pub(super) fn press_tab(
    element: Stateful<Div>,
    tab: &FileTab,
    cx: &Context<Workspace>,
) -> Stateful<Div> {
    let FileTab { group, path, .. } = *tab;
    let select = select_tab(group, path.to_path_buf());
    press_row(element, TAB_PADDING, cx, select).on_mouse_down(
        MouseButton::Right,
        menu_tab_listener(group, path, tab.id.clone(), cx),
    )
}
