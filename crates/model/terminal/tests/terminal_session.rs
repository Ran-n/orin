// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 15:28:18.096192
//+ Revised: 	2026/11/26 07:06:48.706858
// -----------------------------------------------------------------------------

//! The session's accessors against a real shell: its process, its output counter, its scrollback,
//! and the PATH it starts with.

use std::{
    env,
    ffi::OsString,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use orin_terminal::{Session, TerminalSnapshot};

/// Wait until `condition` holds of the session's screen, failing on a shown error or a timeout.
fn wait_until(session: &Session, what: &str, condition: impl Fn(&TerminalSnapshot) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let snapshot = session.snapshot();
        assert!(
            snapshot.error.is_none(),
            "terminal error: {:?}",
            snapshot.error
        );
        if condition(&snapshot) {
            return;
        }
        assert!(Instant::now() < deadline, "{what} timed out: {snapshot:?}");
        thread::sleep(Duration::from_millis(20));
    }
}

/// Whether a screen line is exactly `text`: the output of an `echo`, not the typed command.
fn shows_line(snapshot: &TerminalSnapshot, text: &str) -> bool {
    snapshot.text.lines().any(|line| line.trim() == text)
}

#[test]
fn integration_a_session_has_a_shell_process_and_its_counter_moves_with_output() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = Session::spawn_shell(directory.path(), 24, 100).unwrap();
    assert!(session.process_id().is_some_and(|id| id > 0));
    let before = session.generation();
    session.write(b"echo ORIN_COUNTER\r").unwrap();
    wait_until(&session, "the echoed line", |snapshot| {
        shows_line(snapshot, "ORIN_COUNTER")
    });
    assert!(
        session.generation() > before,
        "the screen changed, so the counter must have risen"
    );
    session.stop().unwrap();
}

#[test]
fn integration_scrolling_reaches_the_history_and_returns_to_the_live_screen() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = Session::spawn_shell(directory.path(), 10, 80).unwrap();
    let commands: String = (1..=40)
        .map(|line| format!("echo ORIN_LINE_{line:02}\r"))
        .collect();
    session.write(commands.as_bytes()).unwrap();
    wait_until(&session, "the last echoed line", |snapshot| {
        shows_line(snapshot, "ORIN_LINE_40")
    });
    assert_eq!(
        session.snapshot().scrollback,
        0,
        "the live screen comes first"
    );
    session.scroll(25).unwrap();
    assert_eq!(
        session.snapshot().scrollback,
        25,
        "older output past one screen is shown"
    );
    session.scroll(-1_000).unwrap();
    assert_eq!(
        session.snapshot().scrollback,
        0,
        "scrolling back returns to live"
    );
    session.stop().unwrap();
}

#[test]
fn integration_the_shell_starts_with_the_path_it_is_given() {
    let directory = tempfile::tempdir().unwrap();
    let marker = "orin-marker-path";
    // Beside the system folders, which a person's own start-up files need; those may add others.
    let (path, print_path): (OsString, &[u8]) = if cfg!(windows) {
        (marker.into(), b"echo %PATH%\r")
    } else {
        let folders = env::var_os("PATH").unwrap_or_default();
        let folders = env::split_paths(&folders).chain([PathBuf::from(marker)]);
        (
            env::join_paths(folders).unwrap(),
            b"case :$PATH: in *:orin-marker-path:*) echo orin-marker-path;; esac\r",
        )
    };
    let mut session = Session::spawn_shell_in_path(directory.path(), 24, 100, Some(&path)).unwrap();
    session.write(print_path).unwrap();
    wait_until(&session, "the printed PATH", |snapshot| {
        shows_line(snapshot, marker)
    });
    session.stop().unwrap();
}

#[test]
fn integration_a_shell_at_its_prompt_is_idle_and_one_running_a_program_is_not() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = Session::spawn_shell(directory.path(), 24, 100).unwrap();
    session.write(b"echo ORIN_READY\r").unwrap();
    wait_until(&session, "the prompt", |snapshot| {
        shows_line(snapshot, "ORIN_READY")
    });
    let deadline = Instant::now() + Duration::from_secs(10);
    while !session.is_idle().unwrap() {
        assert!(
            Instant::now() < deadline,
            "the shell never settled at its prompt"
        );
        thread::sleep(Duration::from_millis(50));
    }
    let wait: &[u8] = if cfg!(windows) {
        b"ping -n 30 127.0.0.1 > NUL\r"
    } else {
        b"sleep 30\r"
    };
    session.write(wait).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while session.is_idle().unwrap() {
        assert!(
            Instant::now() < deadline,
            "the running program was never seen"
        );
        thread::sleep(Duration::from_millis(50));
    }
    session.stop().unwrap();
}
