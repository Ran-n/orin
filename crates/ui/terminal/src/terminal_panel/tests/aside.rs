/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:39.913025
+ Revised: 	2026/12/23 17:25:39.913025
*/

//! Shells of projects not shown: each goes on, and comes back with its own project alone.

use super::{super::ShellFolder, panel, real_shell::started};
use gpui::{TestAppContext, VisualTestContext};
use std::{path::Path, sync::Arc};

fn at(root: &str, generation: u64) -> Option<ShellFolder> {
    Some(ShellFolder {
        root: root.into(),
        generation,
    })
}

fn stop_all(panel: &gpui::Entity<super::TerminalPanel>, cx: &mut VisualTestContext) {
    let shells = panel.read_with(cx, |panel, _| panel.sessions());
    for shell in shells {
        shell.lock().unwrap().stop().unwrap();
    }
}

#[gpui::test]
fn component_a_shell_goes_on_while_another_project_is_shown(cx: &mut TestAppContext) {
    let (panel, _, _) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(at("project", 1));
            panel.shell_ready(started(1), window, cx);
            let first = panel.session().cloned().unwrap();
            panel.set_aside();
            panel.set_folder(at("other", 2));
            assert!(panel.session().is_none(), "the other has none yet");
            assert!(first.lock().unwrap().snapshot().running);
            assert_eq!(panel.sessions().len(), 1, "still stopped at quit");
            panel.set_aside();
            panel.set_folder(at("project", 3));
            assert!(Arc::ptr_eq(&first, panel.session().unwrap()));
        })
    });
    stop_all(&panel, window);
}

#[gpui::test]
fn component_a_shell_that_starts_late_joins_the_project_it_was_asked_for(cx: &mut TestAppContext) {
    let (panel, _, _) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(at("project", 1));
            panel.starting = true;
            panel.set_aside();
            panel.set_folder(at("other", 2));
            assert!(!panel.starting);
            panel.shell_ready(started(1), window, cx);
            assert!(panel.session().is_none(), "not the other's");
            panel.set_aside();
            panel.set_folder(at("project", 3));
            assert!(panel.session().is_some());
            assert!(!panel.starting);
        })
    });
    stop_all(&panel, window);
}

#[gpui::test]
fn component_closing_a_project_not_shown_hands_over_its_shell(cx: &mut TestAppContext) {
    let (panel, _, _) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    let shell = window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(at("project", 1));
            panel.shell_ready(started(1), window, cx);
            panel.set_aside();
            panel.set_folder(at("other", 2));
            assert!(panel.detach_aside(Path::new("elsewhere")).is_none());
            let shell = panel.detach_aside(Path::new("project")).unwrap();
            assert!(panel.sessions().is_empty());
            shell
        })
    });
    shell.lock().unwrap().stop().unwrap();
}
