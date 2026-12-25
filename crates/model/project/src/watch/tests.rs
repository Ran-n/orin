// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:47.789762
//+ Revised: 	2026/11/25 21:05:27.685549
// -----------------------------------------------------------------------------

//! Which changes count as project work, and how events and errors are kept until asked for.

use super::*;
use notify::event::AccessKind;

#[test]
fn access_events_are_ignored_and_mutations_coalesce() {
    let state = WatchState::default();
    state.record(Ok(Event::new(EventKind::Access(AccessKind::Any))));
    assert!(!state.take(Path::new("root")).unwrap());
    for _ in 0..100 {
        state.record(Ok(Event::new(EventKind::Any)));
    }
    assert!(state.take(Path::new("root")).unwrap());
    assert!(!state.take(Path::new("root")).unwrap());
}

#[test]
fn unit_changes_the_system_had_no_room_to_name_count_as_a_change() {
    // A burst larger than the watcher's buffer is reported as "look again", with no path.
    let state = WatchState::default();
    let look_again = Event::new(EventKind::Other).set_flag(notify::event::Flag::Rescan);
    state.record(Ok(look_again));
    assert!(state.take(Path::new("root")).unwrap());
}

#[test]
fn errors_remain_visible_independently_from_pending_mutations() {
    let state = WatchState::default();
    state.record(Ok(Event::new(EventKind::Any)));
    state.record(Err(notify::Error::generic("first fixture failure")));
    state.record(Err(notify::Error::generic("second fixture failure")));
    let error = state.take(Path::new("root")).unwrap_err().to_string();
    assert!(error.contains("2 errors") && error.contains("first fixture failure"));
    assert!(state.take(Path::new("root")).unwrap());
    assert!(!state.take(Path::new("root")).unwrap());
}

#[test]
fn polling_never_blocks_while_a_callback_owns_error_state() {
    let state = WatchState::default();
    let _guard = state.failure.lock().unwrap();
    assert!(!state.take(Path::new("root")).unwrap());
}

#[test]
fn generated_paths_are_ignored_but_git_index_head_and_refs_are_relevant() {
    let state = WatchState::default();
    for path in [
        "target/debug/app",
        "ui/node_modules/pkg/file",
        ".venv/lib/file",
        "build/output",
        "dist/app",
        ".git/objects/object",
        ".git/logs/HEAD",
    ] {
        state.record(Ok(Event::new(EventKind::Any).add_path(PathBuf::from(path))));
        assert!(!state.take(Path::new("root")).unwrap(), "{path}");
    }
    for path in [
        "src/main.rs",
        "src/build/main.rs",
        "docs/dist/index.html",
        ".git/index",
        ".git/HEAD",
        ".git/refs/heads/main",
    ] {
        state.record(Ok(Event::new(EventKind::Any).add_path(PathBuf::from(path))));
        assert!(state.take(Path::new("root")).unwrap(), "{path}");
    }
}

#[test]
fn unit_a_store_outside_the_project_counts_whatever_folder_it_is_in() {
    let state = WatchState {
        root: PathBuf::from("/node_modules/repo/app"),
        git_dir: Some(PathBuf::from("/node_modules/repo/.git")),
        ..WatchState::default()
    };
    for (path, counts) in [
        ("/node_modules/repo/.git/index", true),
        ("/node_modules/repo/.git/HEAD", true),
        ("/node_modules/repo/.git/objects", false),
        ("/node_modules/repo/.git/logs", false),
    ] {
        assert_eq!(state.path_counts(Path::new(path)), counts, "{path}");
    }
}

#[test]
fn regression_a_failure_under_generated_folders_is_not_reported() {
    // A link in `node_modules` that can't be followed said automatic refresh was broken.
    let state = WatchState::default();
    let failed = |path: &str| Err(notify::Error::generic("loop").add_path(PathBuf::from(path)));
    state.record(failed("packages/a/node_modules/lib"));
    assert!(!state.take(Path::new("root")).unwrap());
    state.record(failed("src"));
    assert!(state.take(Path::new("root")).is_err());
}

#[test]
fn regression_running_out_of_watches_is_reported_wherever_it_happens() {
    // In `node_modules` it was taken for a generated folder's failure, though it ends the watch of
    // every folder after it.
    let state = WatchState::default();
    let error = notify::Error::new(notify::ErrorKind::MaxFilesWatch);
    state.record(Err(error.add_path(PathBuf::from("a/node_modules/b"))));
    assert!(state.take(Path::new("root")).is_err());
}
