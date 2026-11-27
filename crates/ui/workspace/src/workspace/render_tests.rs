// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:08:36.863042
//+ Revised: 	2026/11/27 02:29:56.081008
// -----------------------------------------------------------------------------

//! The whole window drawn headlessly in each layout and option: every region builds and
//! registers its controls without a real window, project, agent or terminal. The rendered
//! suite checks the pixels; this checks that each arrangement draws what it should.

mod agents;
mod banners;
mod caption;
mod closing_input;
mod closing_results;
mod delivery;
mod documents;
pub(crate) mod folder;
mod folders;
mod groups;
mod keyboard;
mod leaving;
mod menus;
mod mission;
#[cfg(feature = "test-support")]
mod picker;
mod places;
#[cfg(feature = "test-support")]
mod recovery;
mod refused;
mod reopening;
mod reported;
mod revealing;
mod room;
mod saving;
mod stale_answers;
mod steps;
mod tab_key;
mod tab_keyboard;
mod tab_keys;
mod tab_strips;
mod unseen;

use super::{Startup, Workspace};
use crate::{options::LaunchOptions, shared::SharedAccess};
use gpui::{
    Entity, Modifiers, MouseButton, MouseDownEvent, TestAppContext, VisualTestContext, point, px,
    size,
};
use orin_settings::{
    LayoutKind, Page, SettingsSection, SettingsStore, SidebarView, WorkspaceSettings,
};
use steps::{
    agents_column_comes_back, assert_split_tabs_draw, each_sidebar_view_has_its_menu, show_all,
    split_groups, workbench_offers_its_agent_options,
};
use tempfile::TempDir;

/// A workspace that starts nothing beside it, in a test window, and the folder of its store.
pub(crate) fn open(
    settings: WorkspaceSettings,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, &mut VisualTestContext, TempDir) {
    let folder = TempDir::new().expect("a temporary folder");
    let startup = Startup {
        options: LaunchOptions::default(),
        store: SettingsStore::new(folder.path().join("settings.json")),
        settings,
        providers: Vec::new(),
        error: None,
        writable: true,
    };
    let (view, window) = cx.add_window_view(|window, cx| Workspace::idle(startup, window, cx));
    (view, window, folder)
}

fn workbench() -> WorkspaceSettings {
    let mut settings = WorkspaceSettings::default();
    settings.layout.kind = LayoutKind::Workbench;
    settings.layout.terminal_open = false;
    settings
}

/// Draw the window `width` wide and return the ids of the controls it drew.
fn draw(view: &Entity<Workspace>, width: f32, cx: &mut VisualTestContext) -> Vec<String> {
    cx.simulate_resize(size(px(width), px(800.)));
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear();
    });
    view.read_with(cx, |workspace, _| {
        workspace.controls.borrow().keys().cloned().collect()
    })
}

/// Press the control `id` twice at the place it is drawn at first, as a double click does,
/// drawing the window after each press.
fn double_click(view: &Entity<Workspace>, id: &str, cx: &mut VisualTestContext) {
    draw(view, 1440., cx);
    let control = view.read_with(cx, |workspace, _| workspace.controls.borrow()[id].clone());
    for click_count in 1..=2 {
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: point(
                px(control.x + control.width / 2.),
                px(control.y + control.height / 2.),
            ),
            modifiers: Modifiers::none(),
            click_count,
            first_mouse: false,
        });
        draw(view, 1440., cx);
    }
}

fn edit(
    view: &Entity<Workspace>,
    cx: &mut VisualTestContext,
    change: impl FnOnce(&mut WorkspaceSettings),
) {
    view.update(cx, |workspace, cx| workspace.edit_settings(cx, change));
}

fn has(ids: &[String], id: &str) -> bool {
    ids.iter().any(|shown| shown == id)
}

#[gpui::test]
fn component_workbench_draws_each_sidebar_view_without_a_left_bar(cx: &mut TestAppContext) {
    let mut settings = workbench();
    settings.layout.workbench.sidebar.visible = false;
    let (view, cx, _folder) = open(settings, cx);
    let ids = draw(&view, 1280., cx);
    assert!(
        !ids.iter().any(|id| id.starts_with("left-bar")),
        "no left bar"
    );
    assert!(!has(&ids, "editor-actions"), "no … menu without a file");
    each_sidebar_view_has_its_menu(&view, cx);
}

#[gpui::test]
fn component_show_all_agents_reveals_them_in_each_layout(cx: &mut TestAppContext) {
    let mut settings = workbench();
    settings.layout.workbench.view = SidebarView::Explorer;
    settings.layout.supervisor.agents.visible = false;
    let (view, cx, _folder) = open(settings, cx);
    show_all(&view, cx);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(
            workspace.settings(cx).layout.workbench.view,
            SidebarView::Agents
        )
    });
    edit(&view, cx, |settings| {
        settings.layout.kind = LayoutKind::Supervisor
    });
    show_all(&view, cx);
    view.read_with(cx, |workspace, cx| {
        assert!(workspace.settings(cx).layout.supervisor.agents.visible)
    });
}

#[gpui::test]
fn component_workbench_draws_split_groups_and_conversation_tabs(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(split_groups(), cx);
    let ids = draw(&view, 1280., cx);
    assert_split_tabs_draw(&ids);
    agents_column_comes_back(&view, cx);
}

#[gpui::test]
fn component_supervisor_and_the_layout_settings_draw(cx: &mut TestAppContext) {
    let mut settings = WorkspaceSettings::default();
    settings.layout.terminal_open = false;
    let (view, cx, _folder) = open(settings, cx);
    draw(&view, 1280., cx);
    edit(&view, cx, |settings| {
        settings.page = Some(Page::Settings(SettingsSection::Layout))
    });
    let ids = draw(&view, 1280., cx);
    assert!(
        has(&ids, "layout-supervisor") && has(&ids, "layout-workbench"),
        "a card per layout"
    );
    assert!(
        !has(&ids, "agents-as-column"),
        "Supervisor has no agents placement"
    );
    workbench_offers_its_agent_options(&view, cx);
}
