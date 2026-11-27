// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:17:24.460833
//+ Revised: 	2026/11/25 21:05:27.622048
// -----------------------------------------------------------------------------

//! Where the store (`.git`) of the repository a project is inside lies, when that is outside the
//! project: the project is a subfolder of the repository, a linked worktree, or a submodule.
//!
//! Doesn't own: reading anything else of Git's; `git` commands do that.

use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

/// How a `.git` file names the store it stands for.
const POINTER: &str = "gitdir:";

/// How long a `.git` file may be: it holds one path, so a longer one, which would be read into
/// memory, is something else.
const MAX_POINTER_BYTES: u64 = 64 * 1024;

/// The store outside `root` (a canonical path); `None` when there is none, or it is inside.
pub(super) fn outside(root: &Path) -> Option<PathBuf> {
    let found = root
        .ancestors()
        .find_map(|folder| store_of(folder).transpose());
    let store = found?
        .inspect_err(|error| {
            tracing::warn!(target: "orin::project", %error, "the project's repository could not be found");
        })
        .ok()?;
    (!store.starts_with(root)).then_some(store)
}

/// The store a folder's `.git` is or points to, if it has one.
fn store_of(folder: &Path) -> io::Result<Option<PathBuf>> {
    let entry = folder.join(".git");
    if entry.is_dir() {
        // Where it is: the watch doesn't follow a link to it.
        let store = entry.canonicalize()?;
        return Ok(store.join("HEAD").is_file().then_some(store));
    }
    if !entry.is_file() {
        return Ok(None);
    }
    let Some(pointer) = read_pointer(&entry)? else {
        return Ok(None);
    };
    let Some(store) = pointer.trim().strip_prefix(POINTER) else {
        return Ok(None);
    };
    let store = folder.join(store.trim()).canonicalize()?;
    Ok(store.join("HEAD").is_file().then_some(store))
}

/// A `.git` file's text; `None` when it is too long to be a pointer.
fn read_pointer(entry: &Path) -> io::Result<Option<String>> {
    let mut pointer = Vec::new();
    fs::File::open(entry)?
        .take(MAX_POINTER_BYTES + 1)
        .read_to_end(&mut pointer)?;
    if pointer.len() as u64 > MAX_POINTER_BYTES {
        return Ok(None);
    }
    String::from_utf8(pointer)
        .map(Some)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder whose `.git` file names the store `store`, followed by `padding` spaces.
    fn pointing(padding: usize) -> tempfile::TempDir {
        let directory = tempfile::tempdir().unwrap();
        let store = directory.path().join("store");
        fs::create_dir(&store).unwrap();
        fs::write(store.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        let pointer = format!("{POINTER} store{}", " ".repeat(padding));
        fs::write(directory.path().join(".git"), pointer).unwrap();
        directory
    }

    #[test]
    fn unit_a_git_file_names_the_store() {
        let directory = pointing(1);
        assert!(store_of(directory.path()).unwrap().is_some());
    }

    #[test]
    fn regression_an_oversized_git_file_is_not_read() {
        // It was read into memory whole, whatever its size.
        let directory = pointing(64 * 1024);
        assert_eq!(store_of(directory.path()).unwrap(), None);
    }
}
