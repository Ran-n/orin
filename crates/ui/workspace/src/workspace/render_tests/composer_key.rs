/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.373644
+ Revised: 	2026/12/02 16:35:21.373644
*/

//! Go to the message box and back: from the document the key puts the keyboard in the agent's
//! message box, and again gives it back to the document; with no agent it does nothing. And the
//! focus view's Ctrl+Alt+F: it toggles the view, while AltGr+F still types in the editor.

use super::{
    folder::{add_agent, folder, open_folder, show_file},
    open,
};
use crate::{FocusComposer, keymap, shared::SharedAccess, workspace::Workspace};
use gpui::{Entity, FocusHandle, Keystroke, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_settings::{ConversationView, WorkspaceSettings};
use std::path::PathBuf;

fn document(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> FocusHandle {
    view.update(cx, |workspace, cx| {
        workspace.select_file(PathBuf::from("a.rs"), cx)
    });
    cx.run_until_parked();
    show_file(view, 0, cx);
    cx.run_until_parked();
    view.read_with(cx, |workspace, cx| {
        let code = workspace.code_view.read(cx);
        code.editor
            .as_ref()
            .expect("the file's editor")
            .read(cx)
            .focus
            .clone()
    })
}

fn composer(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> FocusHandle {
    view.read_with(cx, |workspace, cx| {
        let list = workspace.agent_list.read(cx);
        list.agents[0].view.read(cx).composer.read(cx).focus.clone()
    })
}

fn focused(handle: &FocusHandle, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| handle.is_focused(window))
}

#[gpui::test]
fn component_the_key_goes_from_the_document_to_the_box_and_back(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    let file = document(&view, cx);
    cx.update(|window, _| window.focus(&file));
    cx.dispatch_action(FocusComposer);
    cx.run_until_parked();
    let message_box = composer(&view, cx);
    assert!(
        focused(&message_box, cx),
        "the keyboard went to the message box"
    );
    cx.dispatch_action(FocusComposer);
    cx.run_until_parked();
    assert!(focused(&file, cx), "and back to the document");
}

#[gpui::test]
fn component_with_no_agent_the_key_does_nothing(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    let file = document(&view, cx);
    cx.update(|window, _| window.focus(&file));
    cx.dispatch_action(FocusComposer);
    cx.run_until_parked();
    assert!(focused(&file, cx));
}

fn conversation_view(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> ConversationView {
    view.read_with(cx, |workspace, cx| {
        workspace.settings(cx).agent_chat.conversation_view
    })
}

#[gpui::test]
fn component_ctrl_alt_f_toggles_the_focus_view_and_altgr_f_still_types(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    cx.update(|_, cx| keymap::apply(&Default::default(), cx));
    let files = folder();
    open_folder(&view, files.path(), cx);
    let file = document(&view, cx);
    cx.update(|window, _| window.focus(&file));
    cx.simulate_keystrokes("ctrl-alt-f");
    assert_eq!(conversation_view(&view, cx), ConversationView::Focus);
    // On a keyboard layout with AltGr, gpui reports AltGr+F as F typing "[", without Ctrl+Alt.
    let altgr_f = Keystroke {
        key_char: Some("[".into()),
        ..Keystroke::parse("f").expect("a key")
    };
    cx.update(|window, cx| window.dispatch_keystroke(altgr_f, cx));
    cx.run_until_parked();
    let text = view.read_with(cx, |workspace, cx| {
        let code = workspace.code_view.read(cx);
        code.editor
            .as_ref()
            .expect("the editor")
            .read(cx)
            .buffer()
            .text()
            .to_owned()
    });
    assert!(text.starts_with('['), "{text:?}");
    assert_eq!(
        conversation_view(&view, cx),
        ConversationView::Focus,
        "not toggled back"
    );
}
