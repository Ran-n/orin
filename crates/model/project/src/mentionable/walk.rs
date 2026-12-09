// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:51.472507
//+ Revised: 	2026/11/30 05:41:51.472507
// -----------------------------------------------------------------------------

//! The files of a folder outside Git, walked with `std::fs`: Git's own store is skipped, links
//! are listed but not followed, and the walk stops once it has enough.

use crate::{ProjectError, io_error};
use std::{fs, path::Path};

/// Up to `limit` files under `root`, relative and `/`-separated.
pub(super) fn files(root: &Path, limit: usize) -> Result<Vec<String>, ProjectError> {
    let mut found = Vec::new();
    let mut folders = vec![String::new()];
    while let Some(folder) = folders.pop() {
        let path = root.join(&folder);
        for entry in fs::read_dir(&path).map_err(|error| io_error(&path, error))? {
            let entry = entry.map_err(|error| io_error(&path, error))?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                tracing::debug!(target: "orin::project", "a name that isn't UTF-8 left out of mentions");
                continue;
            };
            let relative = format!("{folder}{name}");
            match entry.file_type() {
                Ok(kind) if kind.is_dir() && name != ".git" => folders.push(format!("{relative}/")),
                Ok(kind) if !kind.is_dir() => found.push(relative),
                Ok(_) => {}
                Err(error) => return Err(io_error(&entry.path(), error)),
            }
            if found.len() >= limit {
                return Ok(found);
            }
        }
    }
    Ok(found)
}
