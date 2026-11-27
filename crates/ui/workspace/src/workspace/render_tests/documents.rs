// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:00:45.890827
//+ Revised: 	2026/11/24 07:51:57.910402
// -----------------------------------------------------------------------------

//! The documents region drawn headlessly: beside the listing while a document is open, its tabs
//! and actions in its own header, its toggle, and who steps aside on a narrow window.

use super::{draw, edit, has, open};
use crate::{
    explorer::ExplorerEvent, regions::RegionDrag, shared::SharedAccess, workspace::Workspace,
};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};
use orin_settings::{LayoutKind, RegionId, ReviewTab, WorkspaceSettings};
use std::path::PathBuf;

const LISTING: &str = "region-review";
const DOCUMENTS: &str = "region-documents";
const CONVERSATION: &str = "region-conversation";
const TAB: &str = "editor-tab:src/main.rs";
const TOGGLE: &str = "toggle-documents";

/// Supervisor with a document open and the terminal closed.
fn document_open() -> WorkspaceSettings {
    let mut settings = WorkspaceSettings {
        selected_file: Some(PathBuf::from("src/main.rs")),
        ..WorkspaceSettings::default()
    };
    settings.layout.terminal_open = false;
    settings
}

fn toggle_enabled(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<bool> {
    view.read_with(cx, |workspace, _| {
        let controls = workspace.controls.borrow();
        controls.get(TOGGLE).map(|control| control.enabled)
    })
}

fn toggle(id: RegionId, view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| view.update(cx, |workspace, cx| workspace.toggle_side(id, window, cx)));
}

#[gpui::test]
fn component_a_document_has_its_own_region_beside_the_listing(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(document_open(), cx);
    let ids = draw(&view, 1440., cx);
    for id in [
        LISTING,
        DOCUMENTS,
        TAB,
        "editor-actions",
        "review-wide",
        "divider-review-documents",
        "review-tab-files",
    ] {
        assert!(has(&ids, id), "{id} is drawn");
    }
}

#[gpui::test]
fn component_picking_a_listing_never_hides_the_document(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(document_open(), cx);
    for tab in [ReviewTab::Changes, ReviewTab::Files] {
        view.update(cx, |workspace, cx| workspace.pick_review_tab(tab, cx));
        let ids = draw(&view, 1440., cx);
        assert!(has(&ids, DOCUMENTS) && has(&ids, TAB), "{tab:?}");
    }
}

#[gpui::test]
fn component_without_a_document_the_listing_is_alone(cx: &mut TestAppContext) {
    let mut settings = document_open();
    settings.selected_file = None;
    let (view, cx, _folder) = open(settings, cx);
    let ids = draw(&view, 1440., cx);
    assert!(has(&ids, LISTING) && !has(&ids, DOCUMENTS));
    assert!(!has(&ids, "editor-actions"));
    assert!(has(&ids, "review-wide"), "the review has the wide button");
    assert_eq!(toggle_enabled(&view, cx), Some(false), "nothing to show");
}

#[gpui::test]
fn component_the_documents_hide_and_come_back(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(document_open(), cx);
    draw(&view, 1440., cx);
    assert_eq!(toggle_enabled(&view, cx), Some(true));
    toggle(RegionId::Documents, &view, cx);
    let ids = draw(&view, 1440., cx);
    assert!(!has(&ids, DOCUMENTS) && has(&ids, LISTING));
    toggle(RegionId::Documents, &view, cx);
    assert!(has(&draw(&view, 1440., cx), DOCUMENTS));
}

#[gpui::test]
fn component_widening_the_documents_leaves_a_hidden_review_hidden(cx: &mut TestAppContext) {
    let mut settings = document_open();
    settings.layout.supervisor.pane.review.visible = false;
    let (view, cx, _folder) = open(settings, cx);
    for wide in [true, false] {
        cx.update(|window, cx| {
            view.update(cx, |workspace, cx| workspace.toggle_wide_review(window, cx))
        });
        let ids = draw(&view, 1440., cx);
        assert!(has(&ids, DOCUMENTS) && !has(&ids, LISTING), "wide: {wide}");
        assert_eq!(has(&ids, CONVERSATION), !wide, "wide: {wide}");
        view.read_with(cx, |workspace, cx| {
            let pane = workspace.settings(cx).layout.supervisor.pane;
            assert!(!pane.review.visible, "wide: {wide}");
        });
    }
}

#[gpui::test]
fn component_the_review_comes_and_goes_beside_wide_documents(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(document_open(), cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| workspace.toggle_wide_review(window, cx))
    });
    for shown in [false, true] {
        cx.update(|window, cx| {
            view.update(cx, |workspace, cx| workspace.toggle_review(window, cx))
        });
        let ids = draw(&view, 1440., cx);
        assert_eq!(has(&ids, LISTING), shown);
        assert!(
            has(&ids, DOCUMENTS) && !has(&ids, CONVERSATION),
            "still wide"
        );
    }
}

#[gpui::test]
fn component_opening_a_file_shows_hidden_documents_and_leaves_the_listing(cx: &mut TestAppContext) {
    let mut settings = document_open();
    settings.layout.supervisor.pane.documents.visible = false;
    settings.layout.supervisor.pane.review_tab = ReviewTab::Changes;
    let (view, cx, _folder) = open(settings, cx);
    view.update(cx, |workspace, cx| {
        workspace.select_file(PathBuf::from("README.md"), cx)
    });
    let ids = draw(&view, 1440., cx);
    assert!(has(&ids, DOCUMENTS) && has(&ids, "editor-tab:README.md"));
    view.read_with(cx, |workspace, cx| {
        let pane = workspace.settings(cx).layout.supervisor.pane;
        assert_eq!(pane.review_tab, ReviewTab::Changes);
    });
}

#[gpui::test]
fn component_opening_a_file_from_files_keeps_files_picked(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(document_open(), cx);
    view.update(cx, |workspace, cx| {
        assert!(!workspace.shared.read(cx).review_tab_picked);
        workspace.explorer.update(cx, |_, cx| {
            cx.emit(ExplorerEvent::Open(PathBuf::from("README.md")))
        });
    });
    cx.run_until_parked();
    view.read_with(cx, |workspace, cx| {
        assert!(workspace.shared.read(cx).review_tab_picked);
        assert_eq!(workspace.open_review_tab(cx), ReviewTab::Files);
        let open = workspace.settings(cx).selected_file.clone();
        assert_eq!(open, Some(PathBuf::from("README.md")));
    });
}

#[gpui::test]
fn component_on_a_narrow_window_the_agents_step_aside_until_asked_for(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(document_open(), cx);
    let ids = draw(&view, 1000., cx);
    assert!(has(&ids, LISTING) && has(&ids, DOCUMENTS) && !has(&ids, "region-agents"));
    toggle(RegionId::Agents, &view, cx);
    let ids = draw(&view, 1000., cx);
    assert!(has(&ids, "region-agents") && !has(&ids, DOCUMENTS));
    toggle(RegionId::Documents, &view, cx);
    let ids = draw(&view, 1000., cx);
    assert!(has(&ids, DOCUMENTS) && !has(&ids, "region-agents"));
}

#[gpui::test]
fn component_mission_control_shows_a_document_beside_an_agent(cx: &mut TestAppContext) {
    let mut settings = document_open();
    settings.layout.kind = LayoutKind::MissionControl;
    let (view, cx, _folder) = open(settings, cx);
    assert!(!has(&draw(&view, 1440., cx), DOCUMENTS), "the grid alone");
    edit(&view, cx, |settings| {
        settings.layout.mission.showing_agent = true
    });
    let ids = draw(&view, 1440., cx);
    assert!(has(&ids, LISTING) && has(&ids, DOCUMENTS) && has(&ids, TAB));
}

#[gpui::test]
fn component_tabs_left_without_a_shown_file_say_what_to_do(cx: &mut TestAppContext) {
    let mut settings = document_open();
    settings.selected_file = None;
    settings.layout.workbench.groups.tabs[0].push(PathBuf::from("src/main.rs"));
    let (view, cx, _folder) = open(settings, cx);
    let ids = draw(&view, 1440., cx);
    assert!(has(&ids, DOCUMENTS) && has(&ids, TAB));
}

#[gpui::test]
fn regression_a_button_released_outside_the_window_ends_the_drag(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(document_open(), cx);
    draw(&view, 1440., cx);
    view.update(cx, |workspace, _| {
        workspace.drag = Some(RegionDrag::begin_drawer(400., 240., 800.))
    });
    let outside = point(px(-20.), px(300.));
    cx.simulate_mouse_up(outside, MouseButton::Left, Modifiers::none());
    view.read_with(cx, |workspace, _| assert_eq!(workspace.drag, None));
}
