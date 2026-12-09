// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:42.272774
//+ Revised: 	2026/11/30 03:59:38.531028
// -----------------------------------------------------------------------------

//! The profile's requests, as the worker runs them, and what each comes to.

use super::Picture;
use crate::{error::AccountError, picture::PictureError, wire::Account};
use std::{path::PathBuf, sync::Arc};

/// A change of the profile, or the fetch of its picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileCall {
    Prepare,
    Upload,
    Remove,
    Rename,
    Fetch,
}

impl ProfileCall {
    /// Its name in the log and the test driver.
    pub fn key(self) -> &'static str {
        match self {
            Self::Prepare => "prepare_picture",
            Self::Upload => "upload_picture",
            Self::Remove => "remove_picture",
            Self::Rename => "rename",
            Self::Fetch => "fetch_picture",
        }
    }

    /// The first words of its failure's sentence.
    pub(super) fn failed(self) -> &'static str {
        match self {
            Self::Prepare | Self::Upload => "The picture wasn't saved.",
            Self::Remove => "The picture wasn't removed.",
            Self::Rename => "The display name wasn't saved.",
            Self::Fetch => "The picture couldn't be fetched.",
        }
    }
}

/// One profile request, with what it sends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileJob {
    /// The picture of `revision` from the cache folder only: the start-up's, before any request.
    Cached(u64),
    /// The account's picture of `revision` (none: nothing to show, and the cache is emptied), from
    /// the cache when it has it, else from the service, saying the revision `shown` is drawn.
    Fetch {
        revision: Option<u64>,
        shown: Option<u64>,
    },
    /// Read the chosen file and make the PNG the service takes.
    Prepare(PathBuf),
    Upload(Arc<[u8]>),
    Remove,
    Rename(Option<String>),
}

impl ProfileJob {
    pub fn call(&self) -> ProfileCall {
        match self {
            Self::Cached(_) | Self::Fetch { .. } => ProfileCall::Fetch,
            Self::Prepare(_) => ProfileCall::Prepare,
            Self::Upload(_) => ProfileCall::Upload,
            Self::Remove => ProfileCall::Remove,
            Self::Rename(_) => ProfileCall::Rename,
        }
    }
}

/// What a profile request came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileAnswer {
    /// The picture to draw: fetched, or from the cache; `None` when there is none to draw.
    Picture(Option<Picture>),
    /// The picture drawn is still the account's (a 304).
    Unchanged,
    Prepared(Result<Picture, PictureError>),
    /// The account after an upload or a rename.
    Saved(Account),
    Removed,
    /// There is no saved sign-in to send it with.
    NoToken,
    Failed(AccountError),
}

/// Whether the cache folder kept what it was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheState {
    Fine,
    Failed,
}

/// A finished profile request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileOutcome {
    pub call: ProfileCall,
    pub answer: ProfileAnswer,
    pub cache: CacheState,
}
