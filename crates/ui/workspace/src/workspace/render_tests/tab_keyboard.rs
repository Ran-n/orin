// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 23:47:22.622739
//+ Revised: 	2026/11/24 07:51:58.838703
// -----------------------------------------------------------------------------

//! Where the keyboard is after a key moved to another tab: along in its editor or message box from
//! the tabs or what they show, and where it was from anywhere else.

use super::{
    draw,
    folder::add_agent,
    tab_keys::{NEXT, PREVIOUS, press, three_tabs, with_tabs},
};
use crate::{
    code_view::CODE_CONTEXT, layout::tab_strip::FIRST_GROUP_TABS, shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{Entity, FocusHandle, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_settings::AgentsPlacement;

/// More than the controls of the window.
const STOPS: usize = 80;

/// The read of the first group's file arrives: its editor is drawn.
fn file_arrives(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        let path = workspace.settings(cx).document_file(0).cloned();
        let path = path.expect("the group has a file open");
        let project = workspace.project_model.read(cx).project.clone();
        let file = project.expect("a folder is open").read_file(&path);
        let code = workspace.code_view_for(0).clone();
        code.update(cx, |code, cx| code.file_loaded(file, cx));
    });
    draw(view, 1440., cx);
    cx.run_until_parked();
}

fn editor(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> FocusHandle {
    view.read_with(cx, |workspace, cx| {
        let editor = workspace.code_view_for(0).read(cx).editor.clone();
        editor.expect("the editor").read(cx).focus.clone()
    })
}

fn message_box(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> FocusHandle {
    view.read_with(cx, |workspace, cx| {
        let agent = &workspace.agent_list.read(cx).agents[0];
        let composer = agent.view.read(cx).composer.clone();
        composer.read(cx).focus.clone()
    })
}

fn focus(handle: &FocusHandle, view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    cx.update(|window, _| window.focus(handle));
    draw(view, 1440., cx);
}

fn focused(cx: &mut VisualTestContext) -> Option<FocusHandle> {
    cx.update(|window, cx| window.focused(cx))
}

fn in_context(context: &str, cx: &mut VisualTestContext) -> bool {
    let contexts = cx.update(|window, _| window.context_stack());
    contexts.iter().any(|held| held.contains(context))
}

/// Tab until `reached`, starting from the window itself.
fn tab_until(
    view: &Entity<Workspace>,
    cx: &mut VisualTestContext,
    reached: impl Fn(&mut VisualTestContext) -> bool,
) {
    let window = view.read_with(cx, |workspace, _| workspace.focus.clone());
    focus(&window, view, cx);
    for _ in 0..STOPS {
        cx.simulate_keystrokes("tab");
        draw(view, 1440., cx);
        if reached(cx) {
            return;
        }
    }
    panic!("no control there");
}

/// `a.rs` in its editor, which has the keyboard.
fn editing<'a>(
    view: &Entity<Workspace>,
    cx: &'a mut VisualTestContext,
) -> &'a mut VisualTestContext {
    file_arrives(view, cx);
    let editor = editor(view, cx);
    focus(&editor, view, cx);
    cx
}

#[gpui::test]
fn regression_the_next_tabs_editor_takes_the_keyboard(cx: &mut TestAppContext) {
    // The editor that had it went, and the window took the keyboard.
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    let cx = editing(&view, cx);
    let before = editor(&view, cx);
    press(PREVIOUS, &view, cx);
    draw(&view, 1440., cx);
    file_arrives(&view, cx);
    let now = editor(&view, cx);
    assert_ne!(now, before);
    assert_eq!(focused(cx), Some(now));
}

#[gpui::test]
fn component_it_does_after_several_tabs_before_the_first_is_read(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    let cx = editing(&view, cx);
    press(NEXT, &view, cx);
    press(NEXT, &view, cx);
    draw(&view, 1440., cx);
    file_arrives(&view, cx);
    assert_eq!(focused(cx), Some(editor(&view, cx)));
}

#[gpui::test]
fn component_it_does_from_the_tab_strip_too(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    file_arrives(&view, cx);
    tab_until(&view, cx, |cx| in_context(FIRST_GROUP_TABS, cx));
    press(PREVIOUS, &view, cx);
    file_arrives(&view, cx);
    assert_eq!(focused(cx), Some(editor(&view, cx)));
}

#[gpui::test]
fn component_a_keyboard_moved_away_meanwhile_stays_there(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    let cx = editing(&view, cx);
    press(PREVIOUS, &view, cx);
    let message_box = message_box(&view, cx);
    focus(&message_box, &view, cx);
    file_arrives(&view, cx);
    assert_eq!(focused(cx), Some(message_box));
}

#[gpui::test]
fn component_a_keyboard_elsewhere_stays_there(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    file_arrives(&view, cx);
    let message_box = message_box(&view, cx);
    focus(&message_box, &view, cx);
    press(PREVIOUS, &view, cx);
    file_arrives(&view, cx);
    assert_eq!(focused(cx), Some(message_box), "in the agents column");
}

#[gpui::test]
fn component_conversation_tabs_take_it_and_give_it_back(cx: &mut TestAppContext) {
    let mut settings = three_tabs();
    settings.layout.workbench.agents_as = AgentsPlacement::EditorTabs;
    let (view, cx, _folders) = with_tabs(settings, cx);
    add_agent(&view, AgentStatus::Ready, cx);
    press(NEXT, &view, cx);
    let cx = editing(&view, cx);
    press(PREVIOUS, &view, cx);
    draw(&view, 1440., cx);
    let message_box = message_box(&view, cx);
    assert_eq!(focused(cx), Some(message_box));
    press(PREVIOUS, &view, cx);
    draw(&view, 1440., cx);
    file_arrives(&view, cx);
    assert_eq!(focused(cx), Some(editor(&view, cx)), "its c.rs");
}

#[gpui::test]
fn component_a_conversation_shown_from_elsewhere_leaves_the_keyboard(cx: &mut TestAppContext) {
    let mut settings = three_tabs();
    settings.layout.workbench.agents_as = AgentsPlacement::EditorTabs;
    let (view, cx, _folders) = with_tabs(settings, cx);
    add_agent(&view, AgentStatus::Ready, cx);
    press(NEXT, &view, cx);
    file_arrives(&view, cx);
    tab_until(&view, cx, |cx| {
        !in_context(FIRST_GROUP_TABS, cx) && !in_context(CODE_CONTEXT, cx)
    });
    let before = focused(cx);
    press(PREVIOUS, &view, cx);
    draw(&view, 1440., cx);
    view.read_with(cx, |workspace, cx| {
        assert!(workspace.showing_conversation(cx))
    });
    assert_eq!(focused(cx), before);
}
