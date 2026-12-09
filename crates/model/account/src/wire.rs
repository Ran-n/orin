// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.035366
//+ Revised: 	2026/11/29 23:27:59.035366
// -----------------------------------------------------------------------------

//! What the service sends and is sent, as its API reference describes it. Fields an answer has
//! that these don't name are ignored, so a newer service never breaks an older Orin.

use super::secret::Secret;
use serde::Deserialize;
use serde_json::{Value, json};

/// The account as the service describes it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Account {
    pub username: String,
    pub display_name: Option<String>,
    pub created_at: String,
    pub picture_revision: Option<u64>,
}

/// One signed-in device.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Session {
    pub device_name: String,
    pub created_at: String,
    pub last_used_at: String,
    /// The one asking: this computer.
    pub current: bool,
}

/// A new sign-in: the token this computer keeps, and the account.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SignedIn {
    pub token: Secret,
    pub account: Account,
}

/// A new sign-in that also gives a new recovery code: registering, and recovering.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct WithCode {
    pub token: Secret,
    pub recovery_code: Secret,
    pub account: Account,
}

#[derive(Deserialize)]
pub(crate) struct Sessions {
    pub sessions: Vec<Session>,
}

/// The body of every error answer.
#[derive(Deserialize)]
pub(crate) struct ErrorAnswer {
    pub error: ErrorBody,
}

#[derive(Deserialize)]
pub(crate) struct ErrorBody {
    pub code: String,
}

/// A username and password, for registering and signing in, from this device.
#[derive(Clone, Debug)]
pub struct Credentials {
    pub username: String,
    pub password: Secret,
    pub device_name: String,
}

impl Credentials {
    pub(crate) fn body(&self) -> Value {
        json!({
            "username": self.username,
            "password": self.password.expose(),
            "device_name": self.device_name,
        })
    }
}

/// A recovery: the username, the code shown at registering, and the new password.
#[derive(Clone, Debug)]
pub struct Recovery {
    pub username: String,
    pub recovery_code: Secret,
    pub new_password: Secret,
    pub device_name: String,
}

impl Recovery {
    pub(crate) fn body(&self) -> Value {
        json!({
            "username": self.username,
            "recovery_code": self.recovery_code.expose(),
            "new_password": self.new_password.expose(),
            "device_name": self.device_name,
        })
    }
}

/// The current password and its replacement.
#[derive(Clone, Debug)]
pub struct PasswordChange {
    pub current_password: Secret,
    pub new_password: Secret,
}

impl PasswordChange {
    pub(crate) fn body(&self) -> Value {
        json!({
            "current_password": self.current_password.expose(),
            "new_password": self.new_password.expose(),
        })
    }
}
