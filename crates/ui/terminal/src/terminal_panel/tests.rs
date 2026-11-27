// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:29.716924
//+ Revised: 	2026/11/26 16:03:00.481746
// -----------------------------------------------------------------------------

//! The terminal as a component: where shells start, stale starts, and failures it reports.

use super::{ShellFolder, TerminalEvent, TerminalPanel};
use crate::shared::Shared;
use gpui::{AppContext, Entity, TestAppContext};
use orin_process::background::Workers;
use orin_settings::WorkspaceSettings;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

mod real_shell;

fn panel(
    cx: &mut TestAppContext,
) -> (
    Entity<TerminalPanel>,
    Entity<Shared>,
    Rc<RefCell<Vec<TerminalEvent>>>,
) {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let panel = cx.new(|_| TerminalPanel::new(shared.clone(), Default::default(), sender, None));
    let events = Rc::new(RefCell::new(Vec::new()));
    let output = events.clone();
    cx.update(|cx| {
        cx.subscribe(&panel, move |_, event, _| output.borrow_mut().push(*event))
            .detach()
    });
    (panel, shared, events)
}

fn folder(generation: u64) -> ShellFolder {
    ShellFolder {
        root: PathBuf::from("project"),
        generation,
    }
}

#[gpui::test]
fn component_without_a_folder_nothing_can_start(cx: &mut TestAppContext) {
    let (panel, shared, _) = panel(cx);
    panel.update(cx, |panel, cx| {
        assert!(!panel.can_start(cx));
        panel.launch(cx);
        assert!(!panel.starting, "no folder, no shell");
    });
    shared.read_with(cx, |shared, _| assert!(shared.error.is_none()));
}

#[gpui::test]
fn component_a_start_without_workers_is_reported_not_left_pending(cx: &mut TestAppContext) {
    let (panel, shared, _) = panel(cx);
    panel.update(cx, |panel, cx| {
        panel.set_folder(Some(folder(1)));
        assert!(panel.can_start(cx));
        panel.launch(cx);
        assert!(!panel.starting);
    });
    shared.read_with(cx, |shared, _| {
        assert!(
            shared
                .error
                .as_deref()
                .unwrap_or_default()
                .contains("background workers")
        );
    });
}

#[gpui::test]
fn component_closing_the_project_forgets_a_pending_command(cx: &mut TestAppContext) {
    let (panel, _, _) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(Some(folder(1)));
            panel.starting = true;
            panel.run_command("claude login\r".into(), window, cx);
            assert_eq!(panel.input.as_deref(), Some("claude login\r"));
            panel.set_folder(None);
            assert!(panel.input.is_none());
        })
    });
}

#[gpui::test]
fn regression_a_failed_start_drops_the_command_typed_for_it(cx: &mut TestAppContext) {
    let (panel, _shared, _events) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(Some(folder(1)));
            panel.starting = true;
            panel.run_command("claude login\r".into(), window, cx);
            assert!(panel.input.is_some(), "waiting for a shell");
            let started = super::StartedShell {
                generation: 1,
                result: Err(anyhow::anyhow!("no shell")),
            };
            panel.shell_ready(started, window, cx);
            assert!(panel.input.is_none());
        })
    });
}

#[gpui::test]
fn regression_a_folder_opened_while_a_shell_starts_gets_its_own(cx: &mut TestAppContext) {
    let (panel, shared, _events) = panel(cx);
    shared.update(cx, |shared, _| {
        shared.workers = Some(Workers::new(1, 4).expect("a worker starts"));
    });
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(Some(folder(1)));
            panel.starting = true;
            panel.set_folder(Some(folder(2)));
            panel.run_command("claude login\r".into(), window, cx);
            let stale = super::StartedShell {
                generation: 1,
                result: Err(anyhow::anyhow!("no shell")),
            };
            panel.shell_ready(stale, window, cx);
            assert!(panel.starting, "a shell for the folder open now");
            assert_eq!(panel.input.as_deref(), Some("claude login\r"), "kept");
            assert!(panel.focus_on_start);
        })
    });
    shared.read_with(cx, |shared, _| assert_eq!(shared.error, None));
}

#[gpui::test]
fn component_a_failed_start_shows_why(cx: &mut TestAppContext) {
    let (panel, shared, events) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(Some(folder(1)));
            let started = super::StartedShell {
                generation: 1,
                result: Err(anyhow::anyhow!("no shell")),
            };
            panel.shell_ready(started, window, cx);
            assert!(panel.shell.is_none());
        })
    });
    shared.read_with(cx, |shared, _| {
        assert!(
            shared
                .error
                .as_deref()
                .unwrap_or_default()
                .contains("terminal could not start")
        );
    });
    assert!(events.borrow().is_empty());
}

#[gpui::test]
fn component_detaching_without_a_shell_hands_over_nothing(cx: &mut TestAppContext) {
    let (panel, _, _) = panel(cx);
    let detached = panel.update(cx, |panel, _| panel.detach());
    assert!(detached.is_none());
}

#[gpui::test]
fn regression_a_command_whose_shell_was_refused_is_forgotten(cx: &mut TestAppContext) {
    // It stayed armed, and was typed unasked into the next shell started by hand.
    let (panel, _, _) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(Some(folder(1)));
            panel.run_command("claude login\r".into(), window, cx);
            assert!(!panel.starting, "no workers take the start");
            assert_eq!(panel.input, None);
        })
    });
}

#[gpui::test]
fn regression_a_command_is_forgotten_when_the_folder_open_now_gets_no_shell(
    cx: &mut TestAppContext,
) {
    // A sign-in waiting behind another folder's shell stayed armed once its own was refused, and
    // the next Start typed it.
    let (panel, _, _) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(Some(folder(1)));
            panel.starting = true;
            panel.set_folder(Some(folder(2)));
            panel.run_command("claude login\r".into(), window, cx);
            assert!(panel.input.is_some(), "it waits for a shell");
            let stale = super::StartedShell {
                generation: 1,
                result: Err(anyhow::anyhow!("no shell")),
            };
            panel.shell_ready(stale, window, cx);
            assert!(!panel.starting, "no workers take the start");
            assert_eq!(panel.input, None);
        })
    });
}

#[gpui::test]
fn regression_a_second_command_while_the_shell_starts_keeps_the_first(cx: &mut TestAppContext) {
    // The second replaced the first unseen, and only it was typed once the shell came.
    let (panel, shared, _events) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(Some(folder(1)));
            panel.starting = true;
            panel.run_command("claude login\r".into(), window, cx);
            panel.run_command("codex login\r".into(), window, cx);
            assert_eq!(panel.input.as_deref(), Some("claude login\r"));
        })
    });
    shared.read_with(cx, |shared, _| {
        let error = shared.error.as_deref().unwrap_or_default();
        assert!(error.contains("Run codex login there"), "{error}");
    });
}
