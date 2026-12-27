/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:32.761983
+ Revised: 	2026/12/27 03:49:32.761983
*/

//! What a failure reads as on screen, in the language in use, and the reasons Orin itself gives.
//!
//! Each error's `Display` is English, for the log; `sentence` says the same to the user. What the
//! system or Git answered is passed on as they worded it.

use crate::{
    MAX_FILE_BYTES, ProjectError, RevertError,
    texts::{files, git, undo},
};
use std::io;
#[cfg(windows)]
use std::path::PathBuf;

/// Why Git failed: in its own words, or in Orin's when it gave none.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum GitFailure {
    /// What Git, or whoever asked it, said.
    #[error("{0}")]
    Said(String),
    #[error("Git isn't installed.")]
    NotInstalled,
    #[error("Git could not finish. Check the repository and try again.")]
    Unfinished,
    #[error("Git could not list the project's files.")]
    NotListed,
    /// Windows only: the name can't be passed to Git, so its filter can't be turned off.
    #[error("A filter in the repository's config has an unreadable name.")]
    UnreadableFilter,
    /// The repository's own config names a filter, which Orin won't run, so nothing is staged.
    #[error(
        "This repository's own settings name a Git filter, which Orin doesn't run. Stage the file in Git."
    )]
    Filtered,
}

impl GitFailure {
    /// The reason, in the language in use.
    pub fn sentence(&self) -> &str {
        match self {
            Self::Said(words) => words,
            Self::NotInstalled => git::not_installed(),
            Self::Unfinished => git::unfinished(),
            Self::NotListed => git::not_listed(),
            Self::UnreadableFilter => git::unreadable_filter(),
            Self::Filtered => git::filtered(),
        }
    }
}

impl From<String> for GitFailure {
    fn from(words: String) -> Self {
        Self::Said(words)
    }
}

impl From<&str> for GitFailure {
    fn from(words: &str) -> Self {
        Self::Said(words.to_owned())
    }
}

/// A reason of Orin's own inside an [`io::Error`], where [`ProjectError::sentence`] finds it again.
#[derive(Debug, thiserror::Error)]
pub(crate) enum FileFault {
    #[error("Only regular text files can be opened")]
    NotText,
    #[error("The reported path is a folder, not a file")]
    Folder,
    /// The document is gone, and its new text stayed in `kept`.
    #[cfg(windows)]
    #[error("{error}; the new text is kept in {}", kept.display())]
    KeptAside { error: io::Error, kept: PathBuf },
}

impl FileFault {
    fn sentence(&self) -> String {
        match self {
            Self::NotText => files::not_text().into(),
            Self::Folder => files::folder_reported().into(),
            #[cfg(windows)]
            Self::KeptAside { error, kept } => files::kept_aside(error, kept.display()),
        }
    }
}

fn io_reason(error: &io::Error) -> String {
    let own = error.get_ref().and_then(|own| own.downcast_ref());
    own.map_or_else(|| error.to_string(), FileFault::sentence)
}

impl ProjectError {
    /// The error in the language in use, for the screen; the log takes its `Display`.
    pub fn sentence(&self) -> String {
        match self {
            Self::Io { path, source } => files::io(path.display(), io_reason(source)),
            Self::InvalidPath => files::invalid_path().into(),
            Self::OutsideRoot => files::outside_root().into(),
            Self::NotDirectory => files::not_directory().into(),
            Self::TooLarge => files::too_large(MAX_FILE_BYTES),
            Self::Binary => files::binary().into(),
            Self::Encoding => files::encoding().into(),
            Self::Conflict => files::conflict().into(),
            Self::Submodule => files::submodule().into(),
            Self::Git(failure) => git::failed(failure.sentence()),
        }
    }
}

impl RevertError {
    /// Why the undo didn't happen, in the language in use; the log takes its `Display`.
    pub fn sentence(&self) -> String {
        match self {
            Self::NoEdits => undo::no_edits().into(),
            Self::NotFound => undo::not_found().into(),
            Self::FoundTwice => undo::found_twice().into(),
            Self::Shortened => undo::shortened().into(),
            Self::Tracked => undo::tracked().into(),
            Self::Project(error) => error.sentence(),
        }
    }
}

#[cfg(test)]
mod tests;
