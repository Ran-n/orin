// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.877431
//+ Revised: 	2026/11/30 03:59:39.611449
// -----------------------------------------------------------------------------

//! The Orin account this computer is signed in to, as far as the first frame needs it: the
//! username, the display name and the picture's revision, so the title bar and the Accounts menu
//! draw the account before any request (the picture itself is in the cache folder). The sign-in
//! itself (its token) is kept in the system's credential store, never here.
//!
//! It also holds the sync of the preferences with the account: the switch, the revision and
//! document last synced (the base of the next merge), and this computer's preferences from before
//! the account's were first applied, for "Keep this computer's instead".

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The longest username kept, in characters: the service's own limit.
pub const MAX_ACCOUNT_NAME: usize = 32;
/// The longest display name kept, in characters: the service's own limit.
pub const MAX_DISPLAY_NAME: usize = 40;
/// The largest synced document kept, as its JSON: the service's own limit.
pub const MAX_SYNCED_DOCUMENT: usize = 32 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct AccountSettings {
    /// Who is signed in; `None` while signed out.
    pub username: Option<String>,
    /// The name shown in place of the username, when the account has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// The revision of the picture kept in the cache folder, when the account has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture_revision: Option<u64>,
    /// Whether the preferences follow the account; on unless turned off on this computer.
    #[serde(skip_serializing_if = "is_on")]
    pub sync: bool,
    /// The revision of the account's preferences last synced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
    /// The document last synced: what both sides had, for the next merge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<Value>,
    /// This computer's synced preferences from before the account's replaced them, until the user
    /// keeps one or the other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_sync: Option<Value>,
}

impl Default for AccountSettings {
    fn default() -> Self {
        Self {
            username: None,
            display_name: None,
            picture_revision: None,
            sync: true,
            revision: None,
            base: None,
            before_sync: None,
        }
    }
}

fn is_on(sync: &bool) -> bool {
    *sync
}

impl AccountSettings {
    pub fn is_signed_out(&self) -> bool {
        self.username.is_none()
    }

    /// Nothing to keep: signed out, with the sync on; left out of the file then.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Whether the username and display name are ones the service could have given: short, with
    /// no control characters.
    pub fn is_valid(&self) -> bool {
        let name_kept = |name: &str| is_kept(name, MAX_DISPLAY_NAME);
        self.username
            .as_deref()
            .is_none_or(|name| is_kept(name, MAX_ACCOUNT_NAME))
            && self.display_name.as_deref().is_none_or(name_kept)
            && self.documents_kept()
    }

    /// Whether the synced documents are objects within the service's limit.
    fn documents_kept(&self) -> bool {
        [&self.base, &self.before_sync]
            .into_iter()
            .flatten()
            .all(|document| {
                document.is_object() && document.to_string().len() <= MAX_SYNCED_DOCUMENT
            })
    }

    /// These settings without a name the file can't hold, which is logged; the next request names
    /// the account again.
    pub(super) fn limit(&mut self) {
        if self.is_valid() {
            return;
        }
        if !self.documents_kept() {
            tracing::warn!(target: "orin::settings", "the synced preferences are not kept: they are too large or damaged; the next sync starts over");
            self.base = None;
            self.revision = None;
            self.before_sync = None;
        }
        if self.is_valid() {
            return;
        }
        tracing::warn!(target: "orin::settings", "the account's names are not kept: they are not ones the service gives");
        self.username = None;
        self.display_name = None;
        self.picture_revision = None;
    }
}

fn is_kept(name: &str, longest: usize) -> bool {
    !name.is_empty() && name.chars().count() <= longest && !name.chars().any(char::is_control)
}
