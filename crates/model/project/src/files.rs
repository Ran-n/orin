// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:12:36.486646
//+ Revised: 	2026/11/26 15:30:43.249525
// -----------------------------------------------------------------------------

//! Bounded text reads and lazy directory enumeration.

use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};

use super::{FileContent, FileVersion, MAX_FILE_BYTES, Project, ProjectError, content, io_error};

/// Folders the Files column never lists. Like VS Code, only Git's own store is hidden; build
/// output such as `target/` is listed and drawn dimmed, so it fades instead of vanishing.
const HIDDEN_DIRECTORIES: &[&str] = &[".git"];

const NOT_A_TEXT_FILE: &str = "Only regular text files can be opened";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub relative_path: PathBuf,
    pub is_dir: bool,
}

impl Project {
    pub fn list_dir(&self, relative: &Path) -> Result<Vec<Entry>, ProjectError> {
        let path = self.resolve(relative)?;
        let mut entries = Vec::new();
        for entry in fs::read_dir(&path).map_err(|error| io_error(&path, error))? {
            let entry = entry.map_err(|error| io_error(&path, error))?;
            entries.extend(self.directory_entry(relative, &entry));
        }
        entries.sort_by(|left, right| {
            right
                .is_dir
                .cmp(&left.is_dir)
                .then_with(|| left.name.cmp(&right.name))
        });
        tracing::debug!(target: "orin::project", count = entries.len(), "directory listed");
        Ok(entries)
    }

    /// The entry as the explorer shows it. One that can't be read is left out: a deleted file
    /// another program still holds open, or a link to nothing, must not hide its whole folder.
    fn directory_entry(&self, parent: &Path, entry: &fs::DirEntry) -> Option<Entry> {
        if broken_link(entry) {
            tracing::debug!(target: "orin::project", "broken symlink excluded from explorer");
            return None;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        self.relative_path(&parent.join(entry.file_name()))
            .and_then(|relative_path| self.listed(name, relative_path))
            .unwrap_or_else(|error| {
                tracing::warn!(target: "orin::project", %error, "an entry that can't be read was left out of its folder's listing");
                None
            })
    }

    /// The entry as the explorer shows it, or `None` when the explorer leaves it out.
    fn listed(&self, name: String, relative_path: PathBuf) -> Result<Option<Entry>, ProjectError> {
        let Some(resolved) = self.resolve_listed(&relative_path)? else {
            return Ok(None);
        };
        let is_dir = resolved.is_dir();
        if is_dir && HIDDEN_DIRECTORIES.contains(&name.as_str()) {
            return Ok(None);
        }
        Ok(Some(Entry {
            name,
            relative_path,
            is_dir,
        }))
    }

    /// Where a listed entry really is; `None` for one the explorer leaves out.
    fn resolve_listed(&self, relative: &Path) -> Result<Option<PathBuf>, ProjectError> {
        match self.resolve(relative) {
            Ok(path) => Ok(Some(path)),
            Err(ProjectError::OutsideRoot) => {
                tracing::warn!(target: "orin::project", "external symlink excluded from explorer");
                Ok(None)
            }
            Err(error) if vanished(&error) => {
                tracing::debug!(target: "orin::project", "entry deleted while its folder was listed");
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    pub fn read_file(&self, relative: &Path) -> Result<FileContent, ProjectError> {
        let path = self.resolve(relative)?;
        let file = open_regular(&path)?;
        let version = FileVersion::capture(&path, &file)?;
        let bytes = read_bounded(&file, &path)?;
        let byte_len = bytes.len();
        let (text, mark) = content::decode(bytes)?;
        if FileVersion::capture(&path, &file)? != version {
            return Err(ProjectError::Conflict);
        }
        tracing::debug!(target: "orin::project", byte_len, "file read");
        Ok(FileContent {
            relative_path: self.relative_path(relative)?,
            text,
            mark,
            byte_len,
            version,
        })
    }
}

fn broken_link(entry: &fs::DirEntry) -> bool {
    entry.file_type().is_ok_and(|kind| kind.is_symlink()) && fs::metadata(entry.path()).is_err()
}

/// Open `path` for reading, refusing anything that isn't a regular file.
fn open_regular(path: &Path) -> Result<File, ProjectError> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // A repository may contain FIFOs. Opening one must never wait for a writer.
        options.custom_flags(libc::O_NONBLOCK);
    }
    let file = options
        .open(path)
        .map_err(|error| io_error(path, folder_or(path, error)))?;
    let metadata = file.metadata().map_err(|error| io_error(path, error))?;
    if metadata.is_dir() {
        return Err(io_error(path, std::io::ErrorKind::IsADirectory.into()));
    }
    if !metadata.is_file() {
        let refused = std::io::Error::new(std::io::ErrorKind::InvalidInput, NOT_A_TEXT_FILE);
        return Err(io_error(path, refused));
    }
    Ok(file)
}

/// Windows refuses to open a folder as "access denied": say what it is instead.
fn folder_or(path: &Path, error: std::io::Error) -> std::io::Error {
    if path.is_dir() {
        std::io::ErrorKind::IsADirectory.into()
    } else {
        error
    }
}

fn read_bounded(file: &File, path: &Path) -> Result<Vec<u8>, ProjectError> {
    if file
        .metadata()
        .map_err(|error| io_error(path, error))?
        .len()
        > MAX_FILE_BYTES as u64
    {
        return Err(ProjectError::TooLarge);
    }
    let mut bytes = Vec::new();
    file.take((MAX_FILE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| io_error(path, error))?;
    Ok(bytes)
}

/// True when `error` says the entry no longer exists. Builds delete temporary files all the
/// time; one that goes between reading a folder and looking at the entry isn't a failure of
/// the whole folder.
pub(crate) fn vanished(error: &ProjectError) -> bool {
    matches!(error, ProjectError::Io { source, .. } if source.kind() == std::io::ErrorKind::NotFound)
}

#[cfg(test)]
mod tests;
