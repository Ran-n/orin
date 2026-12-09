/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.999634
+ Revised: 	2026/12/02 16:35:20.999634
*/

//! Resolve with agent in the Changes tab: the button is drawn only while a project file is in
//! conflict, and a click asks the window to send the conflicts.

use super::{ChangesEvent, ChangesView, tests::view};
use gpui::{Entity, ParentElement, Styled, TestAppContext, VisualTestContext};
use orin_project::{FileStatus, GitStatus};
use std::{cell::RefCell, rc::Rc};

const BUTTON: &str = "changes-resolve-conflicts";

fn set_status(view: &Entity<ChangesView>, files: &[(&str, FileStatus)], cx: &mut TestAppContext) {
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |model, _| {
        let mut git = GitStatus::default();
        for (path, status) in files {
            git.files.insert((*path).into(), *status);
        }
        model.git = Some(git);
    });
}

/// Draw the tab, and say whether the button was drawn.
fn drawn(view: &Entity<ChangesView>, cx: &mut VisualTestContext) -> bool {
    view.update(cx, |view, _| view.controls.borrow_mut().clear());
    cx.draw(
        gpui::Point::default(),
        gpui::size(gpui::px(600.), gpui::px(400.)),
        |_, _| gpui::div().size_full().child(view.clone()),
    );
    view.read_with(cx, |view, _| view.controls.borrow().contains_key(BUTTON))
}

#[gpui::test]
fn component_the_button_shows_only_while_a_file_is_in_conflict(cx: &mut TestAppContext) {
    let view = view(cx);
    set_status(&view, &[("a.rs", FileStatus::Modified)], cx);
    let window = cx.add_window_view(|_, _| gpui::Empty).1;
    assert!(!drawn(&view, window), "no conflict, no button");
    set_status(
        &view,
        &[
            ("a.rs", FileStatus::Conflict),
            ("b.rs", FileStatus::Conflict),
        ],
        window,
    );
    assert!(drawn(&view, window), "two files in conflict");
}

#[gpui::test]
fn component_a_click_asks_the_window_to_resolve(cx: &mut TestAppContext) {
    let view = view(cx);
    set_status(&view, &[("a.rs", FileStatus::Conflict)], cx);
    let asked = Rc::new(RefCell::new(0));
    let heard = asked.clone();
    cx.update(|cx| {
        cx.subscribe(&view, move |_, event: &ChangesEvent, _| {
            if matches!(event, ChangesEvent::ResolveConflicts) {
                *heard.borrow_mut() += 1;
            }
        })
        .detach();
    });
    let window = cx.add_window_view(|_, _| gpui::Empty).1;
    assert!(drawn(&view, window));
    let button = view.read_with(window, |view, _| view.controls.borrow()[BUTTON].clone());
    let middle = gpui::point(
        gpui::px(button.x + button.width / 2.),
        gpui::px(button.y + button.height / 2.),
    );
    window.simulate_click(middle, gpui::Modifiers::default());
    assert_eq!(*asked.borrow(), 1);
}
