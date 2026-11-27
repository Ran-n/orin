// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:26:14.885800
//+ Revised: 	2026/11/27 01:16:28.235090
// -----------------------------------------------------------------------------

//! What the regions do with the room there is: a step past only those drawn, a drawer edge that
//! follows the pointer from where it is, and Settings closed without a folder to show.

use super::{draw, edit, has, open};
use crate::{
    menus::{Menu, MenuPress},
    regions::RegionDrag,
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};
use orin_settings::{LayoutKind, Page, RegionId, SettingsSection, WorkspaceSettings};
use std::path::PathBuf;

/// Whether the control `id` is drawn and can be used.
fn enabled(view: &Entity<Workspace>, id: &str, cx: &mut VisualTestContext) -> Option<bool> {
    view.read_with(cx, |workspace, _| {
        let controls = workspace.controls.borrow();
        controls.get(id).map(|control| control.enabled)
    })
}

fn page(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<Page> {
    view.read_with(cx, |workspace, cx| workspace.settings(cx).page)
}

#[gpui::test]
fn regression_a_region_does_not_step_past_one_set_aside(cx: &mut TestAppContext) {
    // Move left was offered, and changed only the order of a region nobody saw.
    let mut settings = WorkspaceSettings::default();
    settings.layout.terminal_open = false;
    settings.layout.workbench.groups.tabs[0] = vec![PathBuf::from("a.rs")];
    settings.selected_file = Some(PathBuf::from("a.rs"));
    let (view, cx, _store) = open(settings, cx);
    assert!(!has(&draw(&view, 1000., cx), "region-agents"), "set aside");
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            let menu = Menu::Region(RegionId::Conversation);
            let press = MenuPress::new(menu, "region-menu-conversation");
            workspace.toggle_menu(press, window, cx)
        })
    });
    draw(&view, 1000., cx);
    assert_eq!(enabled(&view, "region-menu-left", cx), Some(false));
    assert_eq!(enabled(&view, "region-menu-right", cx), Some(true));
}

#[gpui::test]
fn regression_the_drawer_is_dragged_from_where_it_is_drawn(cx: &mut TestAppContext) {
    // The tab strip above the grid wasn't counted, so the first pixels dragged down moved nothing.
    let mut settings = WorkspaceSettings::default();
    settings.layout.kind = LayoutKind::MissionControl;
    settings.layout.terminal_open = true;
    settings.layout.terminal_height = 2_000.;
    let (view, cx, _store) = open(settings, cx);
    draw(&view, 1440., cx);
    let (edge, drawn) = view.read_with(cx, |workspace, _| {
        let controls = workspace.controls.borrow();
        let drawn = controls["region-terminal"].height;
        (controls["divider-drawer"].clone(), drawn)
    });
    let press = point(px(edge.x + 40.), px(edge.y + edge.height / 2.));
    cx.simulate_mouse_down(press, MouseButton::Left, Modifiers::none());
    let drag = view.read_with(cx, |workspace, _| workspace.drag);
    let Some(RegionDrag::Drawer {
        start_height, max, ..
    }) = drag
    else {
        panic!("the press starts a drag: {drag:?}");
    };
    assert!((start_height - drawn).abs() < 1., "{start_height} {drawn}");
    assert!((max - drawn).abs() < 1., "it can't grow: {max} {drawn}");
}

#[gpui::test]
fn regression_closing_settings_without_a_folder_goes_back_to_welcome(cx: &mut TestAppContext) {
    // Empty regions took Welcome's place, with Recent out of reach.
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            workspace.open_settings(SettingsSection::Appearance, window, cx);
            let page = workspace.settings_page.clone();
            page.update(cx, |page, cx| page.close(window, cx));
        })
    });
    assert_eq!(page(&view, cx), Some(Page::Welcome));
}

#[gpui::test]
fn regression_a_region_key_in_settings_without_a_folder_goes_back_to_welcome(
    cx: &mut TestAppContext,
) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    edit(&view, cx, |settings| {
        settings.page = Some(Page::Settings(SettingsSection::Layout))
    });
    cx.update(|window, cx| view.update(cx, |workspace, cx| workspace.toggle_agents(window, cx)));
    assert_eq!(page(&view, cx), Some(Page::Welcome));
}

#[gpui::test]
fn regression_the_drawer_edge_rests_while_orin_closes(cx: &mut TestAppContext) {
    // Its divider and the grips rest then, but a press on it still started a drag.
    let mut settings = WorkspaceSettings::default();
    settings.layout.kind = LayoutKind::MissionControl;
    settings.layout.terminal_open = true;
    let (view, cx, _store) = open(settings, cx);
    view.update(cx, |workspace, cx| {
        workspace
            .shared
            .update(cx, |shared, _| shared.closing = true)
    });
    draw(&view, 1440., cx);
    assert_eq!(enabled(&view, "divider-drawer", cx), Some(false));
    let edge = view.read_with(cx, |workspace, _| {
        workspace.controls.borrow()["divider-drawer"].clone()
    });
    let press = point(px(edge.x + 40.), px(edge.y + edge.height / 2.));
    cx.simulate_mouse_down(press, MouseButton::Left, Modifiers::none());
    assert_eq!(view.read_with(cx, |workspace, _| workspace.drag), None);
}

#[gpui::test]
fn regression_the_column_dividers_rest_while_orin_closes(cx: &mut TestAppContext) {
    // A press on one started a drag, with the resize cursor, that could move nothing.
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    view.update(cx, |workspace, cx| {
        workspace
            .shared
            .update(cx, |shared, _| shared.closing = true)
    });
    draw(&view, 1440., cx);
    let divider = view.read_with(cx, |workspace, _| {
        let controls = workspace.controls.borrow();
        let (id, divider) = controls
            .iter()
            .find(|(id, _)| id.starts_with("divider-") && id.as_str() != "divider-drawer")
            .expect("a column divider is drawn");
        assert!(!divider.enabled, "{id} rests");
        divider.clone()
    });
    let press = point(px(divider.x + divider.width / 2.), px(divider.y + 40.));
    cx.simulate_mouse_down(press, MouseButton::Left, Modifiers::none());
    assert_eq!(view.read_with(cx, |workspace, _| workspace.drag), None);
}
