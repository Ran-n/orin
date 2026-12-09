// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.004669
//+ Revised: 	2026/11/29 23:27:58.004669
// -----------------------------------------------------------------------------

//! What the card tells the user about the last request: a failure, one sentence per code, or why
//! this computer is signed out now.

use super::Call;
use crate::error::{AccountError, Code};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// `call` failed with `error`.
    Failed { call: Call, error: AccountError },
    /// The service no longer takes the saved sign-in: signed out from another device, or ended.
    SignedOutElsewhere,
    /// The settings named an account, but the credential store has no sign-in for it.
    NotKept,
}

impl Notice {
    /// The sentence the card shows.
    pub fn sentence(&self) -> String {
        match self {
            Self::Failed {
                call,
                error: AccountError::Service(Code::WrongCredentials),
            } => wrong_credentials(*call).into(),
            Self::Failed { error, .. } => error.sentence(),
            Self::SignedOutElsewhere => Code::InvalidToken.sentence().into(),
            Self::NotKept => {
                "This computer's sign-in wasn't kept, so Orin is signed out. Your settings here stay as they are.".into()
            }
        }
    }

    /// Its code, for the log and the test driver.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Failed { error, .. } => error.code(),
            Self::SignedOutElsewhere => "signed_out_elsewhere",
            Self::NotKept => "not_kept",
        }
    }
}

/// What was wrong, in the words of what was asked.
fn wrong_credentials(call: Call) -> &'static str {
    match call {
        Call::Recover => "The username or recovery code is wrong.",
        Call::ChangePassword | Call::DeleteAccount => "The password is wrong.",
        _ => Code::WrongCredentials.sentence(),
    }
}
