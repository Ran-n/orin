// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/27 01:25:05.077039
//+ Revised: 	2026/11/27 02:22:09.078078
// -----------------------------------------------------------------------------

//! The window while Orin quits: no key acts and nothing below the title bar answers a press, since
//! nothing typed or pressed then would be kept or finished. The keyboard goes to the window; the
//! title bar stays free so the window still moves, and its own controls do nothing.

use super::{
    draw,
    folder::{edit_file, folder, open_folder},
    open,
};
use crate::{
    DefaultTextSize, LargerText, NewAgent, OpenProject, OpenSettings, Quit, RefreshProject,
    ResetLayout, SelectAgent1, ShowWelcome, SmallerText, SplitEditorRight, ToggleAgents,
    ToggleMarkdownPreview, ToggleReview, ToggleTerminal, ToggleWideReview,
    regions::{RegionDrag, RegionMove},
    shared::SharedAccess,
    theme,
    workspace::Workspace,
};
use gpui::{Action, Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};
use orin_settings::WorkspaceSettings;
use std::path::PathBuf;

/// A window with `a.rs` open and edited, its editor holding the keyboard, and Orin quitting.
fn quitting_with_the_editor_focused(
    cx: &mut TestAppContext,
) -> (
    Entity<Workspace>,
    &mut VisualTestContext,
    [tempfile::TempDir; 2],
) {
    let settings = WorkspaceSettings {
        selected_file: Some(PathBuf::from("a.rs")),
        ..WorkspaceSettings::default()
    };
    let (view, cx, store) = open(settings, cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    edit_file(&view, 0, cx);
    cx.update(|window, cx| {
        let editor = view.read(cx).code_view_for(0).read(cx).editor.clone();
        window.focus(&editor.expect("the editor").read(cx).focus);
    });
    view.update(cx, |workspace, cx| {
        workspace
            .shared
            .update(cx, |shared, _| shared.closing = true)
    });
    draw(&view, 1440., cx);
    (view, cx, [store, files])
}

/// Where the caret of the editor of `a.rs` is.
fn caret(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> usize {
    view.read_with(cx, |workspace, cx| {
        let editor = workspace.code_view_for(0).read(cx).editor.clone();
        editor.expect("the editor").read(cx).caret()
    })
}

fn window_has_the_keyboard(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| view.read(cx).focus.is_focused(window))
}

#[gpui::test]
fn regression_the_keyboard_leaves_the_editor_once_orin_quits(cx: &mut TestAppContext) {
    // Text typed while the sessions stopped showed as edited, and was neither saved nor kept.
    let (view, cx, _folders) = quitting_with_the_editor_focused(cx);
    assert!(window_has_the_keyboard(&view, cx));
}

#[gpui::test]
fn regression_a_press_reaches_nothing_once_orin_quits(cx: &mut TestAppContext) {
    // A press on the editor took the keyboard back, as one on Send or Allow reached the agent.
    let (view, cx, _folders) = quitting_with_the_editor_focused(cx);
    let editor = view.read_with(cx, |workspace, _| {
        workspace.controls.borrow()["editor-input"].clone()
    });
    view.update(cx, |workspace, cx| {
        let editor = workspace.code_view_for(0).read(cx).editor.clone();
        editor
            .expect("the editor")
            .update(cx, |editor, cx| editor.select(0..0, cx));
    });
    // Far right on the first line, where a press would put the caret at the line's end.
    let first_line = point(px(editor.x + editor.width - 4.), px(editor.y + 6.));
    cx.simulate_mouse_down(first_line, MouseButton::Left, Modifiers::none());
    // The next frame hands the keyboard back to the window anyway; the caret shows the press.
    assert_eq!(caret(&view, cx), 0, "the press reached the editor");
}

#[gpui::test]
fn regression_the_title_bar_stays_free_while_orin_quits(cx: &mut TestAppContext) {
    // The shield over the whole window hid the caption from Windows: for the seconds the quit
    // took, the window could not be moved, minimised or maximised.
    let (_view, cx, _folders) = quitting_with_the_editor_focused(cx);
    let shield = cx
        .debug_bounds("closing-shield")
        .expect("the shield is drawn");
    assert!(shield.origin.y >= px(theme::TITLE_BAR_HEIGHT), "{shield:?}");
    assert!(shield.size.height > px(0.));
}

#[gpui::test]
fn regression_no_shortcut_acts_once_orin_quits(cx: &mut TestAppContext) {
    // The terminal key took the keyboard into the terminal, an agent's key into its composer,
    // and the New agent key opened a menu nothing could be chosen from.
    let (_view, cx, _folders) = quitting_with_the_editor_focused(cx);
    // Every window and text action, and one of each other group: agents, editor groups.
    let actions: [Box<dyn Action>; 17] = [
        Box::new(Quit),
        Box::new(OpenProject),
        Box::new(RefreshProject),
        Box::new(ToggleTerminal),
        Box::new(ToggleAgents),
        Box::new(ToggleReview),
        Box::new(ToggleWideReview),
        Box::new(LargerText),
        Box::new(SmallerText),
        Box::new(DefaultTextSize),
        Box::new(ShowWelcome),
        Box::new(OpenSettings),
        Box::new(ResetLayout),
        Box::new(ToggleMarkdownPreview),
        Box::new(NewAgent),
        Box::new(SelectAgent1),
        Box::new(SplitEditorRight),
    ];
    for action in actions {
        let available = cx.update(|window, cx| window.is_action_available(action.as_ref(), cx));
        assert!(!available, "{}", action.name());
    }
}

#[gpui::test]
fn regression_the_logo_does_not_open_welcome_once_orin_quits(cx: &mut TestAppContext) {
    // The title bar stays free while Orin quits, and its logo put the Welcome page under the
    // shield.
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    view.update(cx, |workspace, cx| {
        workspace
            .shared
            .update(cx, |shared, _| shared.settings.page = None)
    });
    draw(&view, 1440., cx);
    // Where the logo is, read while it is still measured.
    let logo = view.read_with(cx, |workspace, _| {
        workspace.controls.borrow()["open-welcome"].clone()
    });
    view.update(cx, |workspace, cx| {
        workspace
            .shared
            .update(cx, |shared, _| shared.closing = true)
    });
    let ids = draw(&view, 1440., cx);
    // Both Welcome boxes are drawn as unavailable: dimmed, without a hover or tooltip.
    view.read_with(cx, |workspace, _| {
        let controls = workspace.controls.borrow();
        assert!(!controls["open-welcome"].enabled && !controls["command-center"].enabled);
    });
    assert!(ids.iter().any(|id| id == "command-center"));
    let middle = point(px(logo.x + logo.width / 2.), px(logo.y + logo.height / 2.));
    cx.simulate_click(middle, Modifiers::none());
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.settings(cx).page, None)
    });
}

#[gpui::test]
fn regression_a_drag_held_when_orin_quits_is_let_go(cx: &mut TestAppContext) {
    // The root no longer hears the release while closing, so a region move or resize stayed
    // drawn until the window closed.
    let (view, cx, _folders) = quitting_with_the_editor_focused(cx);
    view.update(cx, |workspace, cx| {
        let spans = workspace.region_spans(1440., cx);
        workspace.moving = Some(RegionMove::begin(spans[0].id, &spans, 10.));
        workspace.drag = Some(RegionDrag::begin_drawer(400., 240., 800.));
    });
    draw(&view, 1440., cx);
    view.read_with(cx, |workspace, _| {
        assert!(workspace.moving.is_none() && workspace.drag.is_none())
    });
}
