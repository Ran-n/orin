// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.217792
//+ Revised: 	2026/11/30 03:59:37.973309
// -----------------------------------------------------------------------------

//! The optional Orin account: the client of the account service, the rules for what it accepts,
//! its errors and their sentences, the worker that runs the requests and keeps the token in the
//! system's credential store, the sign-in's states as the app shows them, and the profile: the
//! display name and the picture, prepared here for the service and kept in the cache folder, and
//! the preferences that follow the account, with their merge and sync.
//!
//! Orin works without it; nothing here runs until the user signs in. Nothing here draws.

pub mod client;
pub mod endpoint;
pub mod error;
pub mod flow;
pub mod picture;
pub mod preferences;
pub mod profile;
pub mod rules;
pub mod secret;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;
pub mod wire;
pub mod worker;

pub use client::AccountClient;
pub use endpoint::Endpoint;
pub use error::{AccountError, Code};
pub use flow::{Call, Flow, Notice, Phase};
pub use picture::{PictureCache, PictureError};
pub use preferences::{Stored, SyncAnswer, SyncJob, SyncNotice, SyncStatus, Syncer};
pub use profile::{Picture, Profile, ProfileAnswer, ProfileCall, ProfileJob, ProfileOutcome};
pub use secret::Secret;
pub use worker::{Answer, Job, Keeping, Outcome, Worker};

/// The service name the token is filed under in the system's credential store. A debug build files
/// it apart, so a development sign-in never replaces the one the installed Orin uses.
pub fn credential_service() -> &'static str {
    if cfg!(debug_assertions) {
        "Orin (development build)"
    } else {
        "Orin"
    }
}
