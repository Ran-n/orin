// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:57.648468
//+ Revised: 	2026/11/29 23:27:57.648468
// -----------------------------------------------------------------------------

//! Why a request to the account service failed: one variant per code the service sends, plus the
//! faults on the way to it, each with the sentence the card shows.

/// A failed account request.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AccountError {
    /// The service couldn't be reached; the reason is `orin-http`'s, without addresses.
    #[error("unreachable: {0}")]
    Unreachable(String),
    /// The answer wasn't one the service gives (cut off, not JSON, the wrong shape).
    #[error("the answer could not be read")]
    Unreadable,
    /// A status and code this Orin doesn't know.
    #[error("unexpected answer {status} ({code})")]
    Unexpected { status: u16, code: String },
    /// A code the service sends, as it named it.
    #[error("{}", .0.code())]
    Service(Code),
    /// 429: a rate limit; `Retry-After` says how many seconds to wait, when it said.
    #[error("too_many_attempts")]
    TooManyAttempts { retry_after: Option<u64> },
}

/// The codes in the service's error answers (all but `too_many_attempts`, which carries a wait).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    BadRequest,
    MissingToken,
    InvalidToken,
    WrongCredentials,
    RegistrationClosed,
    NotFound,
    NoPicture,
    MethodNotAllowed,
    UsernameTaken,
    PreferencesChanged,
    NotPng,
    WrongSize,
    BadDisplayName,
    NotAnObject,
    RevisionRequired,
    TooLarge,
    NotJson,
    BadUsername,
    WeakPassword,
    BadDeviceName,
    Internal,
    Busy,
    Unavailable,
}

/// Each code and how the service spells it.
const CODES: [(Code, &str); 23] = [
    (Code::BadRequest, "bad_request"),
    (Code::MissingToken, "missing_token"),
    (Code::InvalidToken, "invalid_token"),
    (Code::WrongCredentials, "wrong_credentials"),
    (Code::RegistrationClosed, "registration_closed"),
    (Code::NotFound, "not_found"),
    (Code::NoPicture, "no_picture"),
    (Code::MethodNotAllowed, "method_not_allowed"),
    (Code::UsernameTaken, "username_taken"),
    (Code::PreferencesChanged, "preferences_changed"),
    (Code::NotPng, "not_png"),
    (Code::WrongSize, "wrong_size"),
    (Code::BadDisplayName, "bad_display_name"),
    (Code::NotAnObject, "not_an_object"),
    (Code::RevisionRequired, "revision_required"),
    (Code::TooLarge, "too_large"),
    (Code::NotJson, "not_json"),
    (Code::BadUsername, "bad_username"),
    (Code::WeakPassword, "weak_password"),
    (Code::BadDeviceName, "bad_device_name"),
    (Code::Internal, "internal"),
    (Code::Busy, "busy"),
    (Code::Unavailable, "unavailable"),
];

impl Code {
    /// Every code, in the order the service's reference lists them.
    pub fn all() -> impl Iterator<Item = Code> {
        CODES.iter().map(|(code, _)| *code)
    }

    /// The code as the service spells it.
    pub fn code(self) -> &'static str {
        CODES
            .iter()
            .find(|(code, _)| *code == self)
            .map_or("unknown", |(_, name)| name)
    }

    /// The code the service spelled `name`.
    pub fn named(name: &str) -> Option<Self> {
        CODES
            .iter()
            .find(|(_, spelled)| *spelled == name)
            .map(|(code, _)| *code)
    }

    /// What the card says. Faults of Orin's own (a request the service didn't expect) all read as
    /// one: there is nothing the user could do about them but try again.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::MissingToken | Self::InvalidToken => {
                "This computer was signed out, perhaps from another device. Your settings here stay as they are."
            }
            Self::WrongCredentials => "The username or password is wrong.",
            Self::RegistrationClosed => {
                "The account service isn't taking new accounts at the moment."
            }
            Self::UsernameTaken => "That username is taken. Try another one.",
            Self::BadUsername => "The service didn't take that username.",
            Self::WeakPassword => {
                "The service didn't take that password: use 10 to 128 characters, not the username."
            }
            Self::BadDeviceName => "The service didn't take this computer's name.",
            Self::Busy => "The account service is busy. Try again in a moment.",
            Self::Unavailable | Self::Internal => {
                "The account service has a problem of its own. Try again later."
            }
            _ => "The account service didn't understand Orin's request. Try again, or update Orin.",
        }
    }
}

impl AccountError {
    /// The sentence the card shows, one per code.
    pub fn sentence(&self) -> String {
        match self {
            Self::Unreachable(_) => {
                "Orin's account service can't be reached. Orin works without it.".into()
            }
            Self::Unreadable | Self::Unexpected { .. } => {
                "The account service's answer couldn't be read. Try again, or update Orin.".into()
            }
            Self::Service(code) => code.sentence().into(),
            Self::TooManyAttempts { retry_after } => too_many(*retry_after),
        }
    }

    /// The code as the service spells it, for the log and the test driver; never anything the
    /// user typed.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unreachable(_) => "unreachable",
            Self::Unreadable => "unreadable",
            Self::Unexpected { .. } => "unexpected",
            Self::Service(code) => code.code(),
            Self::TooManyAttempts { .. } => "too_many_attempts",
        }
    }

    /// The token the request carried is no longer good: this computer is signed out.
    pub fn signed_out(&self) -> bool {
        matches!(self, Self::Service(Code::InvalidToken | Code::MissingToken))
    }
}

/// How long to wait after too many attempts, in the largest whole unit.
fn too_many(retry_after: Option<u64>) -> String {
    match retry_after {
        None | Some(0) => "Too many attempts. Wait a little, then try again.".into(),
        Some(1) => "Too many attempts. Try again in 1 second.".into(),
        Some(seconds @ 2..60) => format!("Too many attempts. Try again in {seconds} seconds."),
        Some(seconds) => match seconds.div_ceil(60) {
            1 => "Too many attempts. Try again in 1 minute.".into(),
            minutes => format!("Too many attempts. Try again in {minutes} minutes."),
        },
    }
}

#[cfg(test)]
mod tests;
