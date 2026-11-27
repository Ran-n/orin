// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:49.000391
//+ Revised: 	2026/11/24 11:25:49.000391
// -----------------------------------------------------------------------------

//! What the end of the session is answered: by the window, while it is busy, and once it is gone.
//!
//! Doesn't own: the messages that ask (`windows`), or what holding back and ending do to the
//! window (`render_tests/banners.rs`).

use super::SessionEnd;
use crate::{
    shared::SharedAccess,
    workspace::{
        Workspace,
        render_tests::{folder::start_workers, open},
    },
};
use gpui::{Entity, TestAppContext, VisualTestContext, WeakEntity};
use orin_settings::WorkspaceSettings;
use std::path::Path;

/// What answers for `view`'s window.
fn session_end(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> SessionEnd {
    cx.update(|window, cx| SessionEnd {
        view: view.downgrade(),
        window: window.to_async(cx),
    })
}

/// A setting changed and not saved yet.
fn change_settings(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        workspace.edit_settings(cx, |settings| settings.markdown_preview = true)
    });
}

fn saved(store: &Path) -> bool {
    std::fs::read_to_string(store.join("settings.json"))
        .is_ok_and(|text| text.contains("\"markdown_preview\": true"))
}

#[gpui::test]
fn component_the_window_is_asked_and_saves_before_it_returns(cx: &mut TestAppContext) {
    let (view, cx, store) = open(WorkspaceSettings::default(), cx);
    start_workers(&view, cx);
    change_settings(&view, cx);
    let session_end = session_end(&view, cx);
    assert!(session_end.may_end());
    session_end.end();
    assert!(saved(store.path()));
}

#[gpui::test]
fn regression_a_busy_window_holds_the_session_back(cx: &mut TestAppContext) {
    let (view, cx, store) = open(WorkspaceSettings::default(), cx);
    start_workers(&view, cx);
    change_settings(&view, cx);
    let session_end = session_end(&view, cx);
    cx.update(|_, _| {
        assert!(
            !session_end.may_end(),
            "nothing is known about unsaved edits"
        );
        session_end.end();
    });
    assert!(!saved(store.path()), "the busy window was left alone");
    assert!(session_end.may_end(), "asked again, it answers");
}

#[gpui::test]
fn regression_a_window_that_is_gone_holds_nothing_back(cx: &mut TestAppContext) {
    // Only the view being gone was known from a busy window; a closed window held sign-out back.
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let session_end = session_end(&view, cx);
    cx.update(|window, _| window.remove_window());
    cx.run_until_parked();
    assert!(session_end.may_end());
    session_end.end();
}

#[gpui::test]
fn component_a_view_that_is_gone_holds_nothing_back(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let session_end = SessionEnd {
        view: WeakEntity::new_invalid(),
        ..session_end(&view, cx)
    };
    assert!(session_end.may_end());
    session_end.end();
}
