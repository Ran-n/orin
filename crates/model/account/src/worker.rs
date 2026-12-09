// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.109951
//+ Revised: 	2026/11/30 03:59:39.247560
// -----------------------------------------------------------------------------

//! The requests themselves, run one at a time off the window's thread. The worker alone holds the
//! token: it reads it from the credential store the first time it needs it, keeps it there after
//! a sign-in, and deletes it on signing out, on deleting the account and when the service no
//! longer takes it. The window only ever hears what happened.

use super::{
    client::AccountClient,
    error::AccountError,
    flow::Call,
    picture::PictureCache,
    secret::Secret,
    wire::{Account, Credentials, PasswordChange, Recovery, Session},
};
use orin_credentials::CredentialStore;
use std::sync::Arc;

/// The credential store's key for the token.
pub const TOKEN_KEY: &str = "account-token";

/// One request, with what it sends.
#[derive(Clone, Debug)]
pub enum Job {
    Register(Credentials),
    SignIn(Credentials),
    Recover(Recovery),
    SignOut,
    SignOutOthers,
    Sessions,
    ChangePassword(PasswordChange),
    DeleteAccount(Secret),
    /// The one request at start-up: is the saved sign-in still good?
    Check,
}

impl Job {
    pub fn call(&self) -> Call {
        match self {
            Self::Register(_) => Call::Register,
            Self::SignIn(_) => Call::SignIn,
            Self::Recover(_) => Call::Recover,
            Self::SignOut => Call::SignOut,
            Self::SignOutOthers => Call::SignOutOthers,
            Self::Sessions => Call::Sessions,
            Self::ChangePassword(_) => Call::ChangePassword,
            Self::DeleteAccount(_) => Call::DeleteAccount,
            Self::Check => Call::Check,
        }
    }
}

/// What a request came to, as the window hears it: never the token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// A new account or a recovery: signed in, with the new recovery code to show once.
    WithCode {
        account: Account,
        code: Secret,
    },
    SignedIn(Account),
    /// The saved sign-in is still good.
    Checked(Account),
    Sessions(Vec<Session>),
    OthersSignedOut,
    PasswordChanged,
    /// Signed out here, whether or not the service heard it.
    SignedOut,
    Deleted,
    /// There is no saved sign-in to use.
    NoToken,
    /// Cancelled while it ran: nothing it did is kept.
    Cancelled,
    Failed(AccountError),
}

impl Answer {
    /// The account the service described, when the answer has it.
    pub fn account(&self) -> Option<&Account> {
        match self {
            Self::WithCode { account, .. } | Self::SignedIn(account) | Self::Checked(account) => {
                Some(account)
            }
            _ => None,
        }
    }
}

/// Where a new sign-in is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeping {
    /// In the system's credential store, so the next start is signed in too.
    Stored,
    /// Only in memory: the store couldn't keep it, so it lasts until Orin quits.
    ThisRun,
}

/// A finished request: its answer, and where its new sign-in is kept when it made one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub answer: Answer,
    pub keeping: Option<Keeping>,
}

impl From<Answer> for Outcome {
    fn from(answer: Answer) -> Self {
        Self {
            answer,
            keeping: None,
        }
    }
}

/// Runs the requests and holds the token.
pub struct Worker {
    client: AccountClient,
    store: Arc<dyn CredentialStore>,
    token: Option<Secret>,
    /// The store was read once, so a missing token isn't looked for again on every request.
    read: bool,
    /// Where the picture is kept; none when the system has no cache folder.
    cache: Option<PictureCache>,
}

mod profile;
mod requests;
mod sync;

impl Worker {
    pub fn new(client: AccountClient, store: Arc<dyn CredentialStore>) -> Self {
        Self {
            client,
            store,
            token: None,
            read: false,
            cache: None,
        }
    }

    /// Keep the picture in `cache`, and delete it there when this computer signs out.
    pub fn with_cache(mut self, cache: Option<PictureCache>) -> Self {
        self.cache = cache;
        self
    }

    /// Run `job`. `cancelled` says whether the window gave up on it meanwhile: a sign-in it no
    /// longer wants is undone instead of kept.
    pub fn run(&mut self, job: Job, cancelled: &dyn Fn() -> bool) -> Outcome {
        let call = job.call();
        let outcome = match job {
            Job::Register(credentials) => self.register(&credentials, cancelled),
            Job::SignIn(credentials) => self.sign_in(&credentials, cancelled),
            Job::Recover(recovery) => self.recover(&recovery, cancelled),
            Job::SignOut => self.sign_out().into(),
            other => self.with_token(other).into(),
        };
        log(call, &outcome.answer);
        outcome
    }

    /// The token, read from the store the first time it is asked for.
    fn token(&mut self) -> Option<Secret> {
        if !self.read {
            self.read = true;
            match self.store.read(TOKEN_KEY) {
                Ok(token) => self.token = token.map(Secret::new),
                Err(error) => {
                    tracing::warn!(target: "orin::account", %error, "The saved sign-in couldn't be read");
                }
            }
        }
        self.token.clone()
    }

    /// Keep a new sign-in's token, in the store when it can.
    fn keep(&mut self, token: Secret) -> Keeping {
        self.read = true;
        let kept = self.store.write(TOKEN_KEY, token.expose());
        self.token = Some(token);
        match kept {
            Ok(()) => Keeping::Stored,
            Err(error) => {
                tracing::warn!(target: "orin::account", %error, "The sign-in is kept for this run only");
                Keeping::ThisRun
            }
        }
    }

    /// Forget the token, here and in the store, and the account's picture with it.
    fn forget(&mut self) {
        self.read = true;
        self.token = None;
        if let Err(error) = self.store.delete(TOKEN_KEY) {
            tracing::error!(target: "orin::account", %error, "The saved sign-in couldn't be deleted");
        }
        self.forget_picture();
    }

    /// Delete the kept picture; a failure is logged, and the next sign-in replaces it.
    fn forget_picture(&self) {
        let cleared = self.cache.as_ref().map(PictureCache::clear);
        if let Some(Err(error)) = cleared {
            tracing::warn!(target: "orin::account", %error, "The cached picture couldn't be deleted");
        }
    }
}

/// One line per request: what it was and what came of it, never what it sent.
fn log(call: Call, answer: &Answer) {
    match answer {
        Answer::Failed(error) => {
            tracing::warn!(target: "orin::account", call = call.key(), code = error.code(), "Account request failed");
        }
        Answer::Cancelled => {
            tracing::info!(target: "orin::account", call = call.key(), "Account request cancelled");
        }
        _ => tracing::info!(target: "orin::account", call = call.key(), "Account request done"),
    }
}

/// Whether `result` failed because the token is no longer good.
fn token_refused<T>(result: &Result<T, AccountError>) -> bool {
    matches!(result, Err(error) if error.signed_out())
}
