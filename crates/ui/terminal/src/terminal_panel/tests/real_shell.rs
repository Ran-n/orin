/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/26 06:49:01.095472
+ Revised: 	2026/12/23 17:25:54.529672
*/

//! The terminal with a real shell behind it: replaced and stale shells stop off the UI thread,
//! and a command is never typed into a program the shell runs.

use super::{folder, panel};
use gpui::TestAppContext;

fn real_shell() -> orin_terminal::Session {
    orin_terminal::Session::spawn_shell(&std::env::temp_dir(), 24, 80).unwrap()
}

pub(super) fn started(generation: u64) -> super::super::StartedShell {
    super::super::StartedShell {
        generation,
        result: Ok(real_shell()),
    }
}

fn wait_until(what: &str, done: impl Fn() -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !done() {
        assert!(std::time::Instant::now() < deadline, "{what}");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[gpui::test]
fn regression_a_replaced_shell_is_stopped_off_the_ui_thread(cx: &mut TestAppContext) {
    // Dropping its session here held the window until the shell had stopped.
    let (panel, _, _) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    let first = window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(Some(folder(1)));
            panel.shell_ready(started(1), window, cx);
            let first = panel.session().cloned().unwrap();
            panel.shell_ready(started(1), window, cx);
            assert!(!std::sync::Arc::ptr_eq(&first, panel.session().unwrap()));
            first
        })
    });
    wait_until("the replaced shell stopped", || {
        first
            .try_lock()
            .is_ok_and(|session| !session.snapshot().running)
    });
    let second = panel.update(window, |panel, _| panel.detach()).unwrap();
    second.lock().unwrap().stop().unwrap();
}

#[gpui::test]
fn regression_a_stale_shell_stops_without_workers(cx: &mut TestAppContext) {
    // The job was refused here, and dropping it stopped the shell on the UI thread with an error
    // in the banner.
    let (panel, shared, _) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.shell_ready(started(1), window, cx);
            assert!(panel.session().is_none());
        })
    });
    shared.read_with(window, |shared, _| assert!(shared.error.is_none()));
}

#[gpui::test]
fn regression_a_command_is_not_typed_into_a_program_the_shell_runs(cx: &mut TestAppContext) {
    // Sign in typed its command into vim, a REPL or a server running in the terminal.
    let (panel, _, _) = panel(cx);
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    let session = window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_folder(Some(folder(1)));
            panel.shell_ready(started(1), window, cx);
            panel.session().cloned().unwrap()
        })
    });
    // The shell's own start runs programs too (Ubuntu's .bashrc runs dircolors and lesspipe), so
    // the wait counts only once the line has printed its marker: the shell has started by then.
    let wait: &[u8] = if cfg!(windows) {
        b"echo ORIN_WAITING & ping -n 30 127.0.0.1 > NUL\r"
    } else {
        b"echo ORIN_WAITING; sleep 30\r"
    };
    session.lock().unwrap().write(wait).unwrap();
    wait_until("the marker prints", || {
        let text = session.lock().unwrap().snapshot().text;
        text.lines().any(|line| line.trim() == "ORIN_WAITING")
    });
    wait_until("the program runs", || {
        !session.lock().unwrap().is_idle().unwrap()
    });
    window.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.run_command("claude login\r".into(), window, cx);
        })
    });
    // The shell's processes are counted off the UI thread.
    window.run_until_parked();
    panel.read_with(window, |panel, cx| {
        let view = panel.shell.as_ref().unwrap().view.read(cx);
        let said = view.error.as_deref().unwrap_or_default();
        assert!(said.contains("claude login"), "{said}");
    });
    let shell = panel.update(window, |panel, _| panel.detach()).unwrap();
    shell.lock().unwrap().stop().unwrap();
}
