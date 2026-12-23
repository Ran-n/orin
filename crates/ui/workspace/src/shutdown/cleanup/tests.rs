/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 19:26:36.120172
+ Revised: 	2026/12/24 00:49:11.234965
*/

//! A quit within its limit, whatever blocks, and what it leaves stopped and saved.

mod account;

use super::{Cleanup, RESTART_TIME, SAVE_TIME, Step, saved_by};
use crate::events::{self, Event};
use crate::workspace::SettingsWriter;
use orin_agents::{AgentSession, Provider};
use orin_process::background::Workers;
use orin_settings::{SettingsStore, WorkspaceSettings};
use orin_terminal::Session;
use orin_ui_update::update_actions::UpdateThread;
use std::{
    path::Path,
    process::Command,
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};

pub(super) fn cleanup(folder: &Path) -> Cleanup {
    Cleanup {
        download: None,
        account: None,
        last_sync: None,
        workers: None,
        watch: None,
        agents: Vec::new(),
        shells: Vec::new(),
        receiver: events::channel().1,
        writer: SettingsWriter::new(SettingsStore::new(folder.join("settings.json"))),
        generation: 1,
        settings: WorkspaceSettings {
            width: 1234.,
            ..WorkspaceSettings::default()
        },
        writable: true,
        relaunch: None,
        images: folder.join("orin-images"),
        chats: Some(folder.join("orin-chats")),
        histories: Vec::new(),
    }
}

#[test]
fn regression_a_blocked_stop_neither_holds_the_quit_nor_loses_the_settings() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (_never, forever) = mpsc::channel::<()>();
    let blocked = std::thread::spawn(move || {
        assert!(forever.recv_timeout(Duration::from_secs(60)).is_err());
    });
    let mut cleanup = cleanup(folder.path());
    cleanup.download = Some(UpdateThread::Stopping(blocked));
    let store = SettingsStore::new(folder.path().join("settings.json"));
    let limit = SAVE_TIME + Duration::from_millis(300);
    let started = Instant::now();
    cleanup.run(limit);
    // The stop blocks for a minute; the quit ends at its limit, with room for a loaded machine.
    assert!(
        started.elapsed() < limit + Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
    let saved = store.load().expect("the settings were saved");
    assert_eq!(saved.width, 1234.);
}

#[test]
fn regression_a_deadline_already_spent_still_saves_the_settings() {
    // The session end's limit was counted after the unsaved text was copied, so slow copies
    // made it run past the five seconds Windows gives; counted from before, the save must still
    // get its time.
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (_never, forever) = mpsc::channel::<()>();
    let blocked = std::thread::spawn(move || {
        assert!(forever.recv_timeout(Duration::from_secs(60)).is_err());
    });
    let mut cleanup = cleanup(folder.path());
    cleanup.download = Some(UpdateThread::Stopping(blocked));
    let store = SettingsStore::new(folder.path().join("settings.json"));
    let started = Instant::now();
    cleanup.run_by(started);
    let took = started.elapsed();
    // The save and the restart get their time and no more, with room for a loaded machine.
    assert!(
        took < SAVE_TIME + RESTART_TIME + Duration::from_secs(2),
        "{took:?}"
    );
    let saved = store.load().expect("the settings were saved");
    assert_eq!(saved.width, 1234.);
}

#[test]
fn regression_a_quit_without_a_restart_gives_its_time_to_the_save() {
    // It was kept back on every quit, so a slow disk had 0.6 s for the last save instead of 1 s.
    let deadline = Instant::now() + SAVE_TIME;
    let restart = Step::new("restart", || ());
    assert_eq!(saved_by(deadline, None), deadline);
    assert_eq!(saved_by(deadline, Some(&restart)), deadline - RESTART_TIME);
}

/// An agent whose process ends at once.
fn agent(folder: &Path) -> Arc<Mutex<AgentSession>> {
    let mut command = Command::new(std::env::current_exe().expect("this test's program"));
    command.arg("--list");
    let session = AgentSession::spawn_command(Provider::Claude, command, folder);
    Arc::new(Mutex::new(session.expect("a session")))
}

#[test]
fn regression_an_agent_that_will_not_stop_does_not_keep_the_others_waiting() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (stuck, other) = (agent(folder.path()), agent(folder.path()));
    let mut cleanup = cleanup(folder.path());
    cleanup.agents = vec![stuck.clone(), other.clone()];
    let held = stuck.lock().expect("the session");
    cleanup.run(SAVE_TIME + Duration::from_secs(5));
    // A step lets its session go when it has stopped it.
    assert_eq!(Arc::strong_count(&other), 1, "stopped");
    assert_eq!(Arc::strong_count(&stuck), 2, "still waiting");
    drop(held);
}

#[test]
fn unit_a_file_that_could_not_be_read_is_not_written_over() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let mut cleanup = cleanup(folder.path());
    cleanup.writable = false;
    cleanup.run(Duration::from_secs(5));
    assert!(!folder.path().join("settings.json").exists());
}

/// Whether the process is still running.
#[cfg(windows)]
fn alive(process: u32) -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, STILL_ACTIVE},
        System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
    };
    let running = STILL_ACTIVE.cast_unsigned();
    // SAFETY: a query-only handle to the test's own process, closed before returning.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if handle.is_null() {
            return false;
        }
        let mut status = 0;
        let alive = GetExitCodeProcess(handle, &mut status) != 0 && status == running;
        CloseHandle(handle);
        alive
    }
}

/// Whether the process is still running; one that ended but isn't collected yet isn't.
#[cfg(unix)]
fn alive(process: u32) -> bool {
    let listed = Command::new("ps")
        .args(["-p", &process.to_string(), "-o", "stat="])
        .output()
        .expect("ps runs");
    let state = String::from_utf8_lossy(&listed.stdout);
    listed.status.success() && !state.trim_start().starts_with('Z')
}

/// Wait until `process` has ended, but not longer than until `deadline`.
fn ends_by(process: u32, deadline: Instant) -> bool {
    while alive(process) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    !alive(process)
}

/// Workers of which one is blocked until `held` closes and the other is about to `send`.
fn busy_workers(held: mpsc::Receiver<()>, send: impl FnOnce() + Send + 'static) -> Workers {
    let workers = Workers::new(2, 2).expect("workers");
    let (running, both) = mpsc::channel();
    let blocked = running.clone();
    let block = move || {
        blocked.send(()).expect("the test waits");
        assert!(held.recv_timeout(Duration::from_secs(60)).is_err());
    };
    workers.submit(block).expect("a worker takes it");
    let finish = move || {
        running.send(()).expect("the test waits");
        // Sent once the quit is stopping the workers, as the race has it, not after a guessed time.
        let closing = orin_process::cancel::Cancel::current();
        let deadline = Instant::now() + Duration::from_secs(10);
        while !closing.is_cancelled() {
            assert!(
                Instant::now() < deadline,
                "the quit never stopped the workers"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        send();
    };
    workers.submit(finish).expect("the other worker takes it");
    for _ in 0..2 {
        both.recv().expect("both are running");
    }
    workers
}

#[test]
fn regression_a_shell_that_finishes_starting_while_quitting_stops_in_time() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let shell = Session::spawn_shell(folder.path(), 24, 80).expect("a shell");
    let process = shell.process_id().expect("its process");
    assert!(alive(process));
    let (sender, receiver) = events::channel();
    let (_never, forever) = mpsc::channel::<()>();
    let mut cleanup = cleanup(folder.path());
    cleanup.receiver = receiver;
    cleanup.workers = Some(busy_workers(forever, move || {
        let started = Event::Shell {
            generation: 1,
            result: Ok(shell),
        };
        sender.send(started).expect("the quit collects it");
    }));
    let started = Instant::now();
    let limit = SAVE_TIME + Duration::from_secs(1);
    cleanup.run(limit);
    // By the quit's own limit, not the blocked worker's later one, with a second for the
    // process to go.
    assert!(limit + Duration::from_secs(1) < orin_process::WORKER_JOIN_LIMIT);
    let stopped = ends_by(process, started + limit + Duration::from_secs(1));
    assert!(stopped, "the shell was left running");
}

/// A folder of sent images, as the agents leave it.
fn images_in(folder: &Path) -> std::path::PathBuf {
    let images = folder.join("orin-images");
    let session = images.join("images").join("1");
    std::fs::create_dir_all(&session).expect("a session's folder");
    std::fs::write(session.join("1.png"), b"\x89PNG\r\n\x1a\n").expect("an image");
    images
}

#[test]
fn integration_a_quit_deletes_the_sent_images_and_chat_folders_however_it_runs() {
    // `run` for Close, Quit, Ctrl+Q, Alt+F4 and an update's restart; `run_by` for log-off and
    // the application told to quit.
    for by_deadline in [false, true] {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let images = images_in(folder.path());
        let chat = folder.path().join("orin-chats").join("2");
        std::fs::create_dir_all(&chat).expect("a chat's folder");
        std::fs::write(chat.join("notes.md"), "kept by the agent").expect("a chat's file");
        let mut cleanup = cleanup(folder.path());
        cleanup.agents = vec![agent(folder.path())];
        if by_deadline {
            cleanup.run_by(Instant::now() + Duration::from_secs(5));
        } else {
            cleanup.run(Duration::from_secs(5));
        }
        assert!(
            !images.exists(),
            "images left after the quit ({by_deadline})"
        );
        assert!(
            !folder.path().join("orin-chats").exists(),
            "chat folders left after the quit ({by_deadline})"
        );
    }
}
