// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:53:55.766547
//+ Revised: 	2026/11/26 10:09:43.946091
// -----------------------------------------------------------------------------

//! A file's changes against the last commit, staged and unstaged together, and how many lines
//! each file gained and lost: what an agent's Changes list shows.
//!
//! A file Git doesn't track yet has no diff of its own, so its text is shown as all added.

mod numstat;
mod submodules;

pub use numstat::{LINE_COUNT_BUDGET, LineChange, NumStat};

use super::{failure, git_output, literal_paths, lossy};
use crate::{Project, ProjectError};
use std::borrow::Cow;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What a quiet `git rev-parse --verify` exits with when there is no such commit.
const NO_COMMIT: i32 = 1;
/// How many characters of paths one command is given: Windows refuses a command line over 32,767,
/// and an agent may report thousands of files.
const MAX_PATH_CHARACTERS: usize = 16_000;
const DIFF_HEAD: [&str; 8] = [
    "diff",
    "--no-ext-diff",
    "--no-color",
    "--no-textconv",
    "--no-renames",
    "--relative",
    super::NOT_INSIDE_SUBMODULES,
    super::NOT_DIFFING_SUBMODULES,
];

/// A diff that shows every line of a file Git doesn't track yet as added.
fn added_file_diff(relative: &Path, text: &str) -> String {
    let name = relative.to_string_lossy().replace('\\', "/");
    let lines: Vec<&str> = text.lines().collect();
    let mut diff = format!(
        "diff --git a/{name} b/{name}\nnew file\n--- /dev/null\n+++ b/{name}\n@@ -0,0 +1,{} @@\n",
        lines.len()
    );
    for line in lines {
        diff.push('+');
        diff.push_str(line);
        diff.push('\n');
    }
    diff
}

/// `paths` in runs short enough for one command line each.
fn batches(paths: &[PathBuf]) -> Vec<&[PathBuf]> {
    let mut batches = Vec::new();
    let mut rest = paths;
    while !rest.is_empty() {
        let mut characters = 0;
        let fitting = rest.iter().take_while(|path| {
            // Two more for the quotes a name with spaces is put in, one for the space after it.
            characters += path.as_os_str().len() + 3;
            characters <= MAX_PATH_CHARACTERS
        });
        let (batch, after) = rest.split_at(fitting.count().max(1));
        batches.push(batch);
        rest = after;
    }
    batches
}

impl Project {
    fn run(&self, mut command: Command, what: &'static str) -> Result<String, ProjectError> {
        let output = git_output(&mut command)?;
        if !output.status.success() {
            tracing::warn!(target: "orin::project", code = output.status.code(), what, "git command failed");
            return Err(ProjectError::Git(failure(&output)));
        }
        Ok(lossy(output.stdout))
    }

    /// The last commit, or the empty tree in a repository that has none yet.
    fn head(&self) -> Result<Cow<'static, str>, ProjectError> {
        let mut command = self.reading()?;
        command.args(["rev-parse", "--verify", "--quiet", "HEAD^{commit}"]);
        let output = git_output(&mut command)?;
        match output.status.code() {
            Some(0) => Ok("HEAD".into()),
            Some(NO_COMMIT) => Ok(self.empty_tree()?.into()),
            code => {
                tracing::warn!(target: "orin::project", code, "the last commit could not be read");
                Err(ProjectError::Git(failure(&output)))
            }
        }
    }

    /// The name of Git's empty tree, which depends on the hash the repository names objects by.
    fn empty_tree(&self) -> Result<String, ProjectError> {
        let mut command = self.reading()?;
        // Nothing comes in, and nothing is written to the repository.
        command.args(["hash-object", "-t", "tree", "--stdin"]);
        let name = self.run(command, "hash-object")?;
        Ok(name.trim_end().to_owned())
    }

    /// Which of `paths` Git tracks (in the index).
    fn tracked(&self, paths: &[PathBuf]) -> Result<HashSet<PathBuf>, ProjectError> {
        let mut tracked = HashSet::new();
        for batch in batches(paths) {
            let mut command = literal_paths(self.reading()?);
            command
                .args(["ls-files", "-z", "--cached", "--"])
                .args(batch);
            let listed = self.run(command, "ls-files")?;
            let listed = listed.split('\0').filter(|path| !path.is_empty());
            tracked.extend(listed.map(PathBuf::from));
        }
        Ok(tracked)
    }

    fn checked(&self, paths: &[PathBuf]) -> Result<Vec<PathBuf>, ProjectError> {
        paths
            .iter()
            .map(|path| self.resolve_missing(path))
            .collect()
    }

    /// `relative`'s changes since the last commit, staged and unstaged together; empty when it
    /// no longer differs. A file in a submodule is refused: this repository doesn't know it.
    pub fn git_diff_head(&self, relative: &Path) -> Result<String, ProjectError> {
        let relative = self.resolve_missing(relative)?;
        let mut command = self.reading_paths()?;
        command
            .args(DIFF_HEAD)
            .arg(&*self.head()?)
            .arg("--")
            .arg(&relative);
        let diff = self.run(command, "diff HEAD")?;
        let untracked = diff.is_empty()
            && self.root().join(&relative).is_file()
            && self.tracked(std::slice::from_ref(&relative))?.is_empty();
        if !untracked {
            tracing::debug!(target: "orin::project", "git diff against HEAD read");
            return Ok(diff);
        }
        if self.submodules_around([&*relative])?.hold(&relative) {
            return Err(ProjectError::Submodule);
        }
        let text = self.read_file(&relative)?.text;
        Ok(added_file_diff(&relative, &text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_paths_are_split_into_batches_that_keep_every_path_in_order() {
        let paths: Vec<PathBuf> = (0..1000)
            .map(|number| PathBuf::from(format!("{}/{number}", "x".repeat(100))))
            .chain([PathBuf::from("y".repeat(MAX_PATH_CHARACTERS))])
            .collect();
        let batches = batches(&paths);
        assert!(batches.len() > 6);
        assert_eq!(batches.concat(), paths);
        for batch in &batches[..batches.len() - 1] {
            let characters: usize = batch.iter().map(|path| path.as_os_str().len()).sum();
            assert!(characters <= MAX_PATH_CHARACTERS);
        }
        assert!(super::batches(&[]).is_empty());
    }

    #[test]
    fn unit_an_untracked_file_shows_as_all_added() {
        let diff = added_file_diff(Path::new("src/new.rs"), "one\ntwo\n");
        assert!(
            diff.contains("+++ b/src/new.rs\n@@ -0,0 +1,2 @@\n+one\n+two\n"),
            "{diff}"
        );
    }
}
