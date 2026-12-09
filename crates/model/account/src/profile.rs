// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:42.106231
//+ Revised: 	2026/11/30 03:59:38.751938
// -----------------------------------------------------------------------------

//! The account's profile as the window shows it: the display name and the picture, what changes
//! them and what comes back. A change shows at once; while it is sent the old value is kept, so a
//! failure puts it back with the reason and Retry. Every step returns the request to send, if
//! any; nothing here sends or draws.

mod face;
mod jobs;
#[cfg(test)]
mod tests;

pub use face::{MAX_DISPLAY_NAME, colour_index, display_name, display_name_problem, initial};
pub use jobs::{CacheState, ProfileAnswer, ProfileCall, ProfileJob, ProfileOutcome};

use crate::{error::AccountError, picture::PictureError};
use image::RgbaImage;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

/// A picture as drawn: its PNG, its pixels, and the revision the service gave it (`None` while
/// it is being sent). The id tells drawn copies of different pictures apart.
#[derive(Clone, Debug)]
pub struct Picture {
    pub id: u64,
    pub revision: Option<u64>,
    pub png: Arc<[u8]>,
    pub image: Arc<RgbaImage>,
}

impl Picture {
    pub fn new(revision: Option<u64>, png: Vec<u8>, image: RgbaImage) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            revision,
            png: png.into(),
            image: Arc::new(image),
        }
    }
}

impl PartialEq for Picture {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Picture {}

/// What the card says about the last change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileNotice {
    /// A request failed; Retry sends it again when it can be.
    Failed {
        call: ProfileCall,
        error: AccountError,
    },
    /// The chosen picture couldn't be used.
    Picture(PictureError),
    /// The picture couldn't be kept in the cache folder; it is fetched again at the next start.
    NotCached,
}

impl ProfileNotice {
    pub fn sentence(&self) -> String {
        match self {
            Self::Failed { call, error } => format!("{} {}", call.failed(), error.sentence()),
            Self::Picture(error) => error.sentence().into(),
            Self::NotCached => "The picture couldn't be kept on this computer, so Orin fetches it again at the next start.".into(),
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Failed { error, .. } => error.code(),
            Self::Picture(error) => error.code(),
            Self::NotCached => "not_cached",
        }
    }
}

/// The profile.
#[derive(Clone, Debug, Default)]
pub struct Profile {
    display_name: Option<String>,
    /// The service's picture revision, as last heard.
    revision: Option<u64>,
    picture: Option<Picture>,
    /// The change being made.
    busy: Option<Change>,
    /// What Retry sends.
    retry: Option<ProfileJob>,
    notice: Option<ProfileNotice>,
    /// Raised on signing out, so a late answer for the account before changes nothing.
    generation: u64,
}

/// A change being made: the request sent, and what it replaced.
#[derive(Clone, Debug)]
struct Change {
    job: ProfileJob,
    before: Before,
}

/// What a change replaced, to put back when it fails.
#[derive(Clone, Debug, Default)]
enum Before {
    #[default]
    Nothing,
    Picture(Option<Picture>),
    Name(Option<String>),
}

mod answers;
mod steps;
