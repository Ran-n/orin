/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 06:19:41.184296
+ Revised: 	2026/12/02 16:35:25.697824
*/

//! Whether Git tracks a file: a tracked file was there before, so no undo of an agent's edits may
//! remove it as one the agent created.
//!
//! Doesn't own: the guards every read runs with (`git.rs`).

use super::{git, literal_paths};
use crate::{Project, ProjectError};
use std::path::Path;

impl Project {
    /// Whether the file at `relative` is in Git's index (committed or staged); `false` outside a
    /// repository.
    pub fn git_tracks(&self, relative: &Path) -> Result<bool, ProjectError> {
        let relative = self.resolve_missing(relative)?;
        let path = relative.to_string_lossy();
        let listed = git(
            literal_paths(self.reading()?),
            &["ls-files", "--", path.as_ref()],
        )?;
        Ok(listed.is_some_and(|listed| !listed.trim().is_empty()))
    }
}
