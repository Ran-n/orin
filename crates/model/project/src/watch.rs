// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 18:00:39.064029
//+ Revised: 	2026/11/25 21:05:27.747192
// -----------------------------------------------------------------------------

//! Native recursive change observation with bounded, coalesced notification state.
//!
//! Doesn't own: finding the repository a project is inside (`git_dir`).

mod git_dir;

use super::{ProjectError, io_error};
use notify::{Config, ErrorKind, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    ffi::OsStr,
    path::{Component, Path, PathBuf},
    sync::{
        Arc, Mutex, TryLockError,
        atomic::{AtomicBool, Ordering},
    },
};

const MAX_ERROR_CHARACTERS: usize = 2048;

#[derive(Default)]
struct WatchState {
    root: PathBuf,
    /// The store of the repository the project is inside, when it lies outside the project.
    git_dir: Option<PathBuf>,
    changed: AtomicBool,
    failure: Mutex<Option<WatchFailure>>,
}

struct WatchFailure {
    first: String,
    count: u64,
}

impl WatchState {
    fn record(&self, result: notify::Result<Event>) {
        match result {
            Ok(event) if !matches!(event.kind, EventKind::Access(_)) && self.relevant(&event) => {
                self.changed.store(true, Ordering::Release);
                orin_process::wake::signal();
            }
            Ok(_) => {}
            Err(error) if self.matters(&error) => self.record_failure(error),
            Err(error) => {
                tracing::debug!(target: "orin::project", %error, "a generated folder can't be watched");
            }
        }
    }

    /// Whether `error` is about project work, or about the watch itself: one that ran out of room
    /// ends it wherever that was.
    fn matters(&self, error: &notify::Error) -> bool {
        matches!(error.kind, ErrorKind::MaxFilesWatch)
            || error.paths.is_empty()
            || error.paths.iter().any(|path| self.path_counts(path))
    }

    fn relevant(&self, event: &Event) -> bool {
        event.paths.is_empty() || event.paths.iter().any(|path| self.path_counts(path))
    }

    /// Whether a change under `path` is project work: not generated output, and of Git's
    /// bookkeeping everything but its objects and logs.
    fn path_counts(&self, path: &Path) -> bool {
        if let Some(inside) = self
            .git_dir
            .as_ref()
            .and_then(|git_dir| path.strip_prefix(git_dir).ok())
        {
            return is_git_state(inside.components().next().map(Component::as_os_str));
        }
        let relative = path.strip_prefix(&self.root).unwrap_or(path);
        let mut names = relative.components().map(Component::as_os_str);
        let mut at_root = true;
        while let Some(name) = names.next() {
            if is_dependency_folder(name) || (at_root && is_build_output(name)) {
                return false;
            }
            at_root = false;
            if name == ".git" {
                return is_git_state(names.next());
            }
        }
        true
    }

    fn record_failure(&self, error: notify::Error) {
        let Ok(mut failure) = self.failure.lock() else {
            tracing::error!(target: "orin::project", "file watcher error state lock was poisoned");
            return;
        };
        if let Some(failure) = failure.as_mut() {
            failure.count = failure.count.saturating_add(1);
        } else {
            *failure = Some(WatchFailure {
                first: error
                    .to_string()
                    .chars()
                    .take(MAX_ERROR_CHARACTERS)
                    .collect(),
                count: 1,
            });
        }
        drop(failure);
        orin_process::wake::signal();
    }

    fn take(&self, root: &Path) -> Result<bool, ProjectError> {
        let failure = match self.failure.try_lock() {
            Ok(mut pending) => pending.take(),
            Err(TryLockError::WouldBlock) => return Ok(false),
            Err(TryLockError::Poisoned(_)) => return Err(unavailable_error(root)),
        };
        if let Some(failure) = failure {
            return Err(failure.to_error(root));
        }
        Ok(self.changed.swap(false, Ordering::AcqRel))
    }
}

/// Whether `part`, a name inside Git's store, says what is staged or checked out: objects and logs
/// only record it.
fn is_git_state(part: Option<&OsStr>) -> bool {
    part.is_none_or(|part| part != "objects" && part != "logs")
}

/// Dependency folders, generated wherever they appear.
fn is_dependency_folder(name: &OsStr) -> bool {
    ["node_modules", ".venv"]
        .iter()
        .any(|ignored| name == *ignored)
}

/// Build output folders; generated only at the project root, since `src/build/` is source.
fn is_build_output(name: &OsStr) -> bool {
    ["target", "build", "dist"]
        .iter()
        .any(|ignored| name == *ignored)
}

fn unavailable_error(root: &Path) -> ProjectError {
    io_error(
        root,
        std::io::Error::other("File watcher error state is unavailable"),
    )
}

impl WatchFailure {
    fn to_error(&self, root: &Path) -> ProjectError {
        io_error(
            root,
            std::io::Error::other(format!(
                "File watcher failed ({} errors): {}",
                self.count, self.first
            )),
        )
    }
}

/// Connects the platform watcher to `state`; the watcher is only as durable as the returned handle.
fn start_watcher(root: &Path, state: Arc<WatchState>) -> Result<RecommendedWatcher, ProjectError> {
    let git_dir = state.git_dir.clone();
    // Links aren't followed: what one points to inside the project is watched where it is, and
    // following one to a folder above it would never end.
    let config = Config::default().with_follow_symlinks(false);
    let mut watcher = RecommendedWatcher::new(move |result| state.record(result), config)
        .map_err(|error| watch_error(root, error))?;
    watcher
        .watch(root, RecursiveMode::Recursive)
        .map_err(|error| watch_error(root, error))?;
    if let Some(git_dir) = git_dir {
        watch_store(&mut watcher, &git_dir);
    }
    Ok(watcher)
}

/// Also notice staging and commits made in a store outside the project. The project is still
/// watched without it, so a failure is only logged.
fn watch_store(watcher: &mut RecommendedWatcher, git_dir: &Path) {
    if let Err(error) = watcher.watch(git_dir, RecursiveMode::NonRecursive) {
        tracing::warn!(target: "orin::project", %error, "the repository outside the project could not be watched");
    }
}

fn watch_error(root: &Path, error: notify::Error) -> ProjectError {
    io_error(root, std::io::Error::other(error.to_string()))
}

fn canonical_directory(root: &Path) -> Result<PathBuf, ProjectError> {
    let root = root.canonicalize().map_err(|error| io_error(root, error))?;
    if !root.is_dir() {
        return Err(ProjectError::NotDirectory);
    }
    Ok(root)
}

/// Owns a platform-native recursive watcher. Construction and destruction may block;
/// keep both on the workspace's background workers, including during project switches.
#[must_use]
pub struct ProjectWatch {
    _watcher: RecommendedWatcher,
    root: PathBuf,
    state: Arc<WatchState>,
}

impl ProjectWatch {
    pub fn new(root: &Path) -> Result<Self, ProjectError> {
        let root = canonical_directory(root)?;
        let state = Arc::new(WatchState {
            root: root.clone(),
            git_dir: git_dir::outside(&root),
            ..WatchState::default()
        });
        let watcher = start_watcher(&root, state.clone())?;
        tracing::info!(target: "orin::project", "native project watch started");
        Ok(Self {
            _watcher: watcher,
            root,
            state,
        })
    }

    /// Drains a compact event batch without waiting for filesystem IO. Pending errors
    /// are reported independently, leaving a pending change available on the next call.
    pub fn take_changed(&self) -> Result<bool, ProjectError> {
        self.state.take(&self.root)
    }
}

#[cfg(test)]
mod tests;
