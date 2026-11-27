// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 23:43:28.020295
//+ Revised: 	2026/11/26 15:30:45.082495
// -----------------------------------------------------------------------------

//! The changed files from the keyboard: Tab reaches the list, the arrow keys walk it, and Enter and
//! Space show a diff.

use super::{
    ChangedFile, ChangesEvent, ChangesView,
    tests::{agent, view},
};
use crate::controls::tab_moves_focus;
use gpui::{
    Entity, InteractiveElement, ParentElement, Styled, TestAppContext, VisualTestContext, px, size,
};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

/// More files than the list has room for.
const FILES: usize = 40;

fn path(number: usize) -> PathBuf {
    PathBuf::from(format!("file{number:02}.rs"))
}

/// A window with the changed files of an agent, where nothing has the keyboard but the window.
pub(super) fn listed(cx: &mut TestAppContext) -> (Entity<ChangesView>, &mut VisualTestContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        let names: Vec<PathBuf> = (0..FILES).map(path).collect();
        let reported: Vec<&str> = names.iter().filter_map(|name| name.to_str()).collect();
        view.set_agent(Some(agent(session, &reported)), cx);
        let files = names.iter().map(|name| ChangedFile {
            reported: name.clone(),
            path: name.clone(),
            change: None,
            gone: false,
        });
        view.stats_loaded(Ok(files.collect()), cx);
    });
    let held = view.clone();
    let (holder, window) = cx.add_window_view(|_, cx| Holder {
        changes: held,
        focus: cx.focus_handle(),
    });
    window.simulate_resize(size(px(300.), px(400.)));
    let focus = holder.read_with(window, |holder, _| holder.focus.clone());
    window.update(|window, _| window.focus(&focus));
    window.run_until_parked();
    (view, window)
}

fn cursor(view: &Entity<ChangesView>, cx: &mut VisualTestContext) -> Option<usize> {
    view.read_with(cx, |view, _| view.cursor_row())
}

fn chosen(view: &Entity<ChangesView>, cx: &mut VisualTestContext) -> Option<PathBuf> {
    view.read_with(cx, |view, _| {
        view.chosen_file().map(|file| file.path.clone())
    })
}

#[gpui::test]
fn regression_tab_and_the_keys_reach_every_changed_file(cx: &mut TestAppContext) {
    // Only the mouse could choose a file: the rows were no tab stops.
    let (view, cx) = listed(cx);
    cx.simulate_keystrokes("tab down down");
    assert_eq!(cursor(&view, cx), Some(2));
    assert_eq!(chosen(&view, cx), Some(path(0)), "moving shows nothing yet");
    cx.simulate_keystrokes("enter");
    assert_eq!(chosen(&view, cx), Some(path(2)));
    cx.simulate_keystrokes("up space");
    assert_eq!(chosen(&view, cx), Some(path(1)));
}

#[gpui::test]
fn component_the_keys_row_scrolls_into_view(cx: &mut TestAppContext) {
    let (view, cx) = listed(cx);
    let offset =
        |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.list_scroll.offset().y);
    cx.simulate_keystrokes("tab end");
    cx.run_until_parked();
    assert_eq!(cursor(&view, cx), Some(FILES - 1));
    assert!(offset(cx) < px(-100.), "{}", offset(cx));
    cx.simulate_keystrokes("home");
    cx.run_until_parked();
    assert!(offset(cx) > px(-10.), "{}", offset(cx));
}

#[gpui::test]
fn component_tab_brings_the_chosen_row_into_view(cx: &mut TestAppContext) {
    let (view, cx) = listed(cx);
    view.update(cx, |view, cx| view.choose(path(FILES - 1), cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(view.list_scroll.offset().y < px(-100.))
    });
}

#[gpui::test]
fn component_keys_do_nothing_while_the_list_hasnt_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = listed(cx);
    cx.simulate_keystrokes("down enter");
    assert_eq!(cursor(&view, cx), Some(0));
    cx.simulate_keystrokes("tab ctrl-down");
    assert_eq!(cursor(&view, cx), Some(0), "nor a chord");
}

#[gpui::test]
fn regression_ctrl_enter_on_the_list_opens_the_marked_file(cx: &mut TestAppContext) {
    // Every key held with Ctrl was dropped before Ctrl+Enter was looked for.
    let (view, cx) = listed(cx);
    let opened = Rc::new(RefCell::new(Vec::new()));
    let heard = opened.clone();
    cx.update(|_, cx| {
        cx.subscribe(&view, move |_, event, _| {
            let ChangesEvent::Open(path) = event;
            heard.borrow_mut().push(path.clone());
        })
        .detach();
    });
    cx.simulate_keystrokes("tab down ctrl-enter");
    assert_eq!(*opened.borrow(), [path(1)]);
    cx.simulate_keystrokes("ctrl-shift-enter alt-enter");
    assert_eq!(opened.borrow().len(), 1, "no other chord does");
}

/// A window that shows only the changes.
struct Holder {
    changes: Entity<ChangesView>,
    focus: gpui::FocusHandle,
}

impl gpui::Render for Holder {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        tab_moves_focus(gpui::div())
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .child(self.changes.clone())
    }
}
