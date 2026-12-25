/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:12:36.609616
+ Revised: 	2026/12/02 16:35:25.603029
*/

//! Git diff and status access without shells, external diff tools, text converters, or the filters
//! a repository's own config names (`filters.rs`).
//!
//! Doesn't own: running a command within its limits (`orin-process`).

mod filters;
mod head;
mod stage;
mod status;
#[cfg(test)]
mod tests;
mod tracked;

pub use head::{LINE_COUNT_BUDGET, LineChange, NumStat};
pub use status::{FileStatus, GitStatus};

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use super::{Project, ProjectError};

/// Where the Git program is, found once. `None` when Git isn't installed.
static GIT: OnceLock<Option<PathBuf>> = OnceLock::new();

pub(crate) const GIT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);
const MAX_GIT_OUTPUT: u64 = 8 * 1024 * 1024;

/// A repository's own config can name programs Git runs while reading (`core.fsmonitor` runs
/// one on every status, a hook when the index is written). Opening a folder must never run code
/// from it, so those are turned off.
const NO_REPOSITORY_PROGRAMS: [&str; 4] = [
    "-c",
    "core.fsmonitor=false",
    "-c",
    "core.hooksPath=/dev/null",
];
/// A partial clone fetches the objects it lacks while reading, through programs its config names
/// (`core.sshCommand`, a remote helper); so nothing is fetched and nothing asked in a terminal.
const NO_FETCHING: [(&str, &str); 3] = [
    ("GIT_NO_LAZY_FETCH", "1"),
    ("GIT_ALLOW_PROTOCOL", "none"),
    ("GIT_TERMINAL_PROMPT", "0"),
];
/// Reading inside a submodule would run the filters of its config, which the project's overrides
/// don't reach; a submodule moved to another commit is still reported.
const NOT_INSIDE_SUBMODULES: &str = "--ignore-submodules=dirty";
/// With `diff.submodule=diff` in its config, a repository has Git run a second `git diff` inside a
/// submodule, where the options here don't reach and the submodule's config names what runs.
const NOT_DIFFING_SUBMODULES: &str = "--submodule=short";
const DIFF: [&str; 6] = [
    "diff",
    "--no-ext-diff",
    "--no-color",
    "--no-textconv",
    NOT_INSIDE_SUBMODULES,
    NOT_DIFFING_SUBMODULES,
];

/// Which of a file's changes a diff shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffChanges {
    /// Working-tree changes not yet staged.
    Unstaged,
    /// Changes staged for the next commit.
    Staged,
}
const STATUS: [&str; 9] = [
    "status",
    NOT_INSIDE_SUBMODULES,
    "--porcelain=v1",
    "-z",
    "--branch",
    "--untracked-files=all",
    // `matching` lists an ignored folder once (`!! target/`); the default mode would
    // list every file under `target/` and `node_modules/`.
    "--ignored=matching",
    "--",
    ".",
];
/// How Git says, in English, that a folder isn't inside a repository.
pub(crate) const NOT_A_REPOSITORY: &str = "not a git repository";

fn git_output(command: &mut Command) -> Result<std::process::Output, ProjectError> {
    // Git translates its messages; "not a git repository" is recognised by its English text.
    command.env("LC_ALL", "C").env("LANGUAGE", "C");
    orin_process::capture::output(command, GIT_TIMEOUT, MAX_GIT_OUTPUT).map_err(|error| {
        tracing::warn!(target: "orin::project", %error, "Git command could not start, or complete within its resource limits");
        ProjectError::Git("Git could not finish. Check the repository and try again.".into())
    })
}

/// What Git wrote to its error stream, as the message of a failure.
pub(crate) fn failure(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_owned()
}

impl Project {
    /// A Git command in the project that only reads, and runs nothing the repository names.
    fn reading(&self) -> Result<Command, ProjectError> {
        let mut command = Command::new(git_program()?);
        command
            .arg("-C")
            .arg(self.root())
            // A plain read may rewrite `.git/index` to refresh cached timestamps; the watcher
            // treats that as a change, so reading would trigger another refresh.
            .arg("--no-optional-locks")
            .args(NO_REPOSITORY_PROGRAMS)
            .envs(NO_FETCHING);
        Ok(command)
    }

    /// [`Project::reading`], for a command that reads files' content: their filters don't run.
    fn reading_content(&self) -> Result<Command, ProjectError> {
        let mut command = self.reading()?;
        filters::disable(&mut command, &self.filter_settings()?)?;
        Ok(command)
    }

    /// [`Project::reading_content`], with paths read and listed literally, as given.
    pub(crate) fn reading_paths(&self) -> Result<Command, ProjectError> {
        Ok(literal_paths(self.reading_content()?))
    }

    pub fn git_diff(&self, relative: &Path, changes: DiffChanges) -> Result<String, ProjectError> {
        let relative = self.resolve_missing(relative)?;
        let mut command = self.reading_paths()?;
        command.args(DIFF);
        let staged = changes == DiffChanges::Staged;
        if staged {
            command.arg("--cached");
        }
        command.arg("--").arg(relative);
        let output = git_output(&mut command)?;
        if !output.status.success() {
            tracing::warn!(target: "orin::project", code = output.status.code(), "git diff failed");
            return Err(ProjectError::Git(failure(&output)));
        }
        tracing::debug!(target: "orin::project", staged, "git diff read");
        Ok(lossy(output.stdout))
    }

    /// The branch and changed files, or `None` when the project isn't in a Git repository's working
    /// tree: a bare repository and a `.git` folder have none.
    pub fn git_status(&self) -> Result<Option<GitStatus>, ProjectError> {
        let started = std::time::Instant::now();
        let (place, filters) = self.place_and_filters();
        let place = place?;
        let Some(prefix) = place.as_deref().and_then(prefix_in_work_tree) else {
            return Ok(None);
        };
        let mut command = self.reading()?;
        filters::disable(&mut command, &filters?)?;
        let output = git(command, &STATUS)?.unwrap_or_default();
        let status = GitStatus::parse(&output, prefix);
        tracing::debug!(
            target: "orin::project",
            changed = status.files.len(),
            ignored = status.ignored.len(),
            elapsed_ms = started.elapsed().as_millis() as u64,
            "git status read"
        );
        Ok(Some(status))
    }
}

impl Project {
    /// Where the project is in its working tree, and its filter settings, asked at the same time:
    /// on a busy machine starting Git takes most of a read, and until it is over the status shown is
    /// the one before.
    fn place_and_filters(&self) -> (Place, Result<Vec<u8>, ProjectError>) {
        const PLACE: [&str; 3] = ["rev-parse", "--is-inside-work-tree", "--show-prefix"];
        // A thread starts under a flag of its own, so it is handed the caller's.
        let cancel = &orin_process::cancel::Cancel::current();
        std::thread::scope(|scope| {
            let filters = scope.spawn(|| cancel.scope(|| self.filter_settings()));
            let place = self.reading().and_then(|command| git(command, &PLACE));
            let filters = filters.join();
            let filters = filters.unwrap_or_else(|panic| std::panic::resume_unwind(panic));
            (place, filters)
        })
    }
}

/// What Git says of the project's place, as [`prefix_in_work_tree`] reads it.
type Place = Result<Option<String>, ProjectError>;

/// The folder's path in its working tree, from whether it is in one and that path, a line each.
fn prefix_in_work_tree(place: &str) -> Option<&str> {
    let (inside, prefix) = place.split_once('\n')?;
    (inside.trim_end() == "true").then(|| prefix.trim_end_matches(['\r', '\n']))
}

/// The Git program, as found on the search path the first time Orin looked for it.
fn git_program() -> Result<&'static Path, ProjectError> {
    GIT.get_or_init(|| locate_git(std::env::var_os("PATH").as_deref()))
        .as_deref()
        .ok_or_else(|| ProjectError::Git("Git isn't installed.".into()))
}

/// Git on `search_path`, taking only its absolute folders: a relative folder is the project's or
/// the working folder's, and Orin must not run a program from there.
fn locate_git(search_path: Option<&OsStr>) -> Option<PathBuf> {
    orin_process::launch::resolve(Path::new("git"), search_path)
}

fn literal_paths(mut command: Command) -> Command {
    command.args(["-c", "core.quotepath=off", "--literal-pathspecs"]);
    command
}

/// Run a Git command that only reads; `None` outside a repository.
fn git(mut command: Command, arguments: &[&str]) -> Result<Option<String>, ProjectError> {
    command.args(["-c", "core.quotepath=off"]).args(arguments);
    let output = git_output(&mut command)?;
    if output.status.success() {
        return Ok(Some(lossy(output.stdout)));
    }
    let message = failure(&output);
    if message.contains(NOT_A_REPOSITORY) {
        return Ok(None);
    }
    tracing::warn!(target: "orin::project", code = output.status.code(), "git command failed");
    Err(ProjectError::Git(message))
}

/// Git's output as text. A file in another encoding, or a name that isn't UTF-8, shows its
/// unreadable bytes as U+FFFD instead of failing the whole diff or status.
pub(crate) fn lossy(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes)
        .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
}
