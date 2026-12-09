/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:46.724419
+ Revised: 	2026/12/02 16:35:25.666242
*/

//! Staging a file for the next commit, Orin's one Git command that writes.
//!
//! It runs with the same guards as the reads: no program the repository's config names, paths
//! taken literally, nothing fetched. A filter from the repository's own config is off while
//! reading; staging without it would store the file unfiltered, so staging is refused instead.
//!
//! Doesn't own: the guards themselves (`git.rs`, `filters.rs`).

use super::{failure, filters, git_output, literal_paths};
use crate::{Project, ProjectError};
use std::path::Path;

/// Shown when the repository's own config names a filter Orin won't run.
const FILTERED: &str = "This repository's own settings name a Git filter, which Orin doesn't run. Stage the file in Git.";

impl Project {
    /// Stages the file at `relative` as it is on disk, a removed file's removal included.
    pub fn git_stage(&self, relative: &Path) -> Result<(), ProjectError> {
        let relative = self.resolve_missing(relative)?;
        if filters::names_untrusted(&self.filter_settings()?) {
            tracing::warn!(target: "orin::project", "staging refused: the repository's config names a filter");
            return Err(ProjectError::Git(FILTERED.into()));
        }
        let mut command = literal_paths(self.reading()?);
        command.args(["add", "--"]).arg(relative);
        let output = git_output(&mut command)?;
        if !output.status.success() {
            tracing::warn!(target: "orin::project", code = output.status.code(), "git add failed");
            return Err(ProjectError::Git(failure(&output)));
        }
        tracing::info!(target: "orin::project", "file staged");
        Ok(())
    }
}
