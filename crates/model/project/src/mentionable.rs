/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 05:41:51.288816
+ Revised: 	2026/12/27 05:07:55.133055
*/

//! The project's files and folders that can be mentioned with `@` in a message: Git's list of
//! tracked and untracked files, leaving out what Git ignores unless asked not to, or, outside a
//! repository, a walk of the folder. At most [`MAX_MENTIONABLE`] files are read.
//!
//! Doesn't own: ranking them against what is typed (`score.rs`), or turning a mention into what
//! is sent (`orin-agents`).

mod score;
mod walk;

pub use score::{MAX_RANKED, ranked};

use super::{
    GitFailure, Project, ProjectError,
    git::{GIT_TIMEOUT, NOT_A_REPOSITORY, failure, lossy},
};
use std::collections::BTreeSet;

/// The most files read for the list.
pub const MAX_MENTIONABLE: usize = 50_000;
/// The most Git may write: 50,000 paths of a few hundred bytes each, with room to spare.
const MAX_LIST_OUTPUT: u64 = 32 * 1024 * 1024;

/// Whether files Git ignores (`.gitignore`, `.git/info/exclude`, the global excludes) are listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ignored {
    LeftOut,
    Included,
}

/// The mentionable paths, relative to the project and `/`-separated; folders end with `/`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mentionable {
    pub paths: Vec<String>,
    /// More files than [`MAX_MENTIONABLE`] were there; only the first were read.
    pub cut: bool,
}

impl Project {
    /// The files and folders a message may mention. Read off the UI thread: Git or the walk may
    /// take a while in a large project.
    pub fn mentionable_paths(&self, ignored: Ignored) -> Result<Mentionable, ProjectError> {
        let files = match self.git_files(ignored)? {
            Some(files) => files,
            None => walk::files(self.root(), MAX_MENTIONABLE + 1)?,
        };
        Ok(with_folders(files))
    }

    /// Git's list of files; `None` outside a repository.
    fn git_files(&self, ignored: Ignored) -> Result<Option<Vec<String>>, ProjectError> {
        let mut command = self.reading_paths()?;
        command.args(["ls-files", "-z", "--cached", "--others"]);
        if ignored == Ignored::LeftOut {
            command.arg("--exclude-standard");
        }
        command.env("LC_ALL", "C").env("LANGUAGE", "C");
        let mut list = || orin_process::capture::output(&mut command, GIT_TIMEOUT, MAX_LIST_OUTPUT);
        // Asked once more, as the Git status is: on a busy computer Git may only have been slow.
        let output = list()
            .or_else(|error| {
                tracing::debug!(target: "orin::project", %error, "git ls-files is asked once more");
                list()
            })
            .map_err(|error| {
                tracing::warn!(target: "orin::project", %error, "git ls-files could not finish");
                ProjectError::Git(GitFailure::NotListed)
            })?;
        if output.status.success() {
            let listed = lossy(output.stdout);
            let files = listed.split('\0').filter(|path| !path.is_empty());
            return Ok(Some(
                files.take(MAX_MENTIONABLE + 1).map(str::to_owned).collect(),
            ));
        }
        let message = failure(&output);
        if message.contains(NOT_A_REPOSITORY) {
            return Ok(None);
        }
        tracing::warn!(target: "orin::project", code = output.status.code(), "git ls-files failed");
        Err(ProjectError::Git(message.into()))
    }
}

/// The first [`MAX_MENTIONABLE`] files, once each and sorted, then every folder they are in.
fn with_folders(mut files: Vec<String>) -> Mentionable {
    let cut = files.len() > MAX_MENTIONABLE;
    files.truncate(MAX_MENTIONABLE);
    files.sort();
    files.dedup();
    let folders: BTreeSet<String> = files
        .iter()
        .flat_map(|file| {
            file.match_indices('/')
                .map(|(end, _)| file[..=end].to_owned())
        })
        .collect();
    files.extend(folders);
    Mentionable { paths: files, cut }
}

#[cfg(test)]
mod tests;
