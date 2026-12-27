/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:33.199420
+ Revised: 	2026/12/27 03:49:33.199420
*/

//! Why the running executable couldn't be replaced: mostly the system's words, else Orin's own.

use crate::texts::failure as texts;
use std::io;

/// Why the running executable couldn't be replaced. Orin's own reasons travel inside an
/// [`io::Error`] and are found in it again.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReplaceFault {
    /// In the system's words.
    #[error("{0}")]
    System(String),
    #[error("it is in no folder")]
    NoFolder,
    /// A virus scanner may have taken it away.
    #[error("the new version isn't there")]
    NewVersionGone,
    /// The previous version couldn't be put back either: `copy` is where it was kept.
    #[error("{reason}; a copy of it is at {copy}")]
    CopyKept { reason: Box<Self>, copy: String },
}

impl ReplaceFault {
    /// The reason in the language in use, to put in a longer sentence.
    pub fn sentence(&self) -> String {
        match self {
            Self::System(words) => words.clone(),
            Self::NoFolder => texts::no_folder().into(),
            Self::NewVersionGone => texts::new_version_gone().into(),
            Self::CopyKept { reason, copy } => texts::copy_kept(reason.sentence(), copy),
        }
    }
}

impl From<&io::Error> for ReplaceFault {
    fn from(error: &io::Error) -> Self {
        let own = error.get_ref().and_then(|own| own.downcast_ref::<Self>());
        own.cloned()
            .unwrap_or_else(|| Self::System(error.to_string()))
    }
}

impl From<&str> for ReplaceFault {
    fn from(words: &str) -> Self {
        Self::System(words.to_owned())
    }
}
