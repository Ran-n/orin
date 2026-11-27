// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:53:55.845632
//+ Revised: 	2026/11/26 06:49:01.277224
// -----------------------------------------------------------------------------

//! A changed file an agent reported, as a path in the project, even once the file is gone:
//! an agent may delete what it reports, and the Changes list still shows it.

use crate::{Project, ProjectError, io_error};
use std::fs;
use std::path::{Path, PathBuf};

impl Project {
    /// Normalizes an agent-reported file to its canonical project-relative path.
    /// Performs filesystem IO and must run on a background worker.
    pub fn reported_file(&self, reported: &Path) -> Result<PathBuf, ProjectError> {
        let path = if reported.is_absolute() {
            reported.to_owned()
        } else {
            self.root.join(self.relative_path(reported)?)
        };
        let canonical = path
            .canonicalize()
            .map_err(|error| io_error(&path, error))?;
        let relative = canonical
            .strip_prefix(&self.root)
            .map_err(|_| ProjectError::OutsideRoot)?;
        ensure_is_file(&path, &canonical)?;
        Ok(relative.to_owned())
    }

    /// `reported` (absolute or relative) as a project-relative path; the file may not exist. The
    /// project folder itself is refused: as a changed file it would be an empty path.
    /// Performs filesystem IO and must run on a background worker.
    pub fn reported_change(&self, reported: &Path) -> Result<PathBuf, ProjectError> {
        let relative = if reported.is_absolute() {
            self.absolute_change(reported)?
        } else {
            self.resolve_missing(reported)?
        };
        if relative.as_os_str().is_empty() {
            return Err(ProjectError::InvalidPath);
        }
        Ok(relative)
    }

    /// Whether `relative` names something on disk in the project, a broken link included.
    /// Performs filesystem IO and must run on a background worker.
    pub fn contains_entry(&self, relative: &Path) -> bool {
        self.root().join(relative).symlink_metadata().is_ok()
    }

    fn absolute_change(&self, reported: &Path) -> Result<PathBuf, ProjectError> {
        let existing = deepest_existing(reported)?;
        let canonical = existing
            .canonicalize()
            .map_err(|error| io_error(existing, error))?;
        let inside = canonical
            .strip_prefix(self.root())
            .map_err(|_| ProjectError::OutsideRoot)?;
        let rest = reported
            .strip_prefix(existing)
            .map_err(|_| ProjectError::InvalidPath)?;
        self.resolve_missing(&inside.join(rest))
    }
}

/// The deepest part of `reported` that still exists says where the path really is, links resolved.
fn deepest_existing(reported: &Path) -> Result<&Path, ProjectError> {
    let mut existing = reported;
    while !existing
        .try_exists()
        .map_err(|error| io_error(existing, error))?
    {
        existing = existing.parent().ok_or(ProjectError::OutsideRoot)?;
    }
    Ok(existing)
}

fn ensure_is_file(path: &Path, canonical: &Path) -> Result<(), ProjectError> {
    let metadata = fs::metadata(canonical).map_err(|error| io_error(path, error))?;
    if metadata.is_file() {
        return Ok(());
    }
    Err(io_error(
        path,
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "The reported path is a folder, not a file",
        ),
    ))
}
