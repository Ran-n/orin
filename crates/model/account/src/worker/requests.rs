// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.189526
//+ Revised: 	2026/11/30 03:59:39.182450
// -----------------------------------------------------------------------------

//! Each request the worker runs, and what it does with the token.

use super::{Answer, Job, Outcome, Worker, token_refused};
use crate::{
    error::AccountError,
    secret::Secret,
    wire::{Credentials, Recovery},
};

impl Worker {
    pub(super) fn register(
        &mut self,
        credentials: &Credentials,
        cancelled: &dyn Fn() -> bool,
    ) -> Outcome {
        match self.client.register(credentials) {
            // The user never saw the recovery code, so the account is deleted again rather than
            // left with a name taken and no way back in.
            Ok(made) if cancelled() => {
                let undone = self
                    .client
                    .delete_account(&made.token, &credentials.password);
                if let Err(error) = undone {
                    tracing::warn!(target: "orin::account", code = error.code(), "A cancelled registration couldn't be undone");
                }
                Answer::Cancelled.into()
            }
            Ok(made) => self.signed_in_with(
                made.token,
                Answer::WithCode {
                    account: made.account,
                    code: made.recovery_code,
                },
            ),
            Err(error) => Answer::Failed(error).into(),
        }
    }

    pub(super) fn sign_in(
        &mut self,
        credentials: &Credentials,
        cancelled: &dyn Fn() -> bool,
    ) -> Outcome {
        match self.client.sign_in(credentials) {
            Ok(signed) if cancelled() => {
                self.drop_session(&signed.token);
                Answer::Cancelled.into()
            }
            Ok(signed) => self.signed_in_with(signed.token, Answer::SignedIn(signed.account)),
            Err(error) => Answer::Failed(error).into(),
        }
    }

    pub(super) fn recover(&mut self, recovery: &Recovery, cancelled: &dyn Fn() -> bool) -> Outcome {
        match self.client.recover(recovery) {
            // The new password is set; the session it made is ended, so signing in with it works.
            Ok(made) if cancelled() => {
                self.drop_session(&made.token);
                Answer::Cancelled.into()
            }
            Ok(made) => self.signed_in_with(
                made.token,
                Answer::WithCode {
                    account: made.account,
                    code: made.recovery_code,
                },
            ),
            Err(error) => Answer::Failed(error).into(),
        }
    }

    /// Signing out always signs this computer out, whether or not the service hears it.
    pub(super) fn sign_out(&mut self) -> Answer {
        if let Some(token) = self.token() {
            self.drop_session(&token);
        }
        self.forget();
        Answer::SignedOut
    }

    /// The requests that need the saved sign-in; a refused token signs this computer out.
    pub(super) fn with_token(&mut self, job: Job) -> Answer {
        let Some(token) = self.token() else {
            self.forget_picture();
            return Answer::NoToken;
        };
        let answer = match job {
            Job::Check => answered(self.client.account(&token), Answer::Checked),
            Job::Sessions => answered(self.client.sessions(&token), Answer::Sessions),
            Job::SignOutOthers => answered(self.client.sign_out_others(&token), |()| {
                Answer::OthersSignedOut
            }),
            Job::ChangePassword(change) => {
                answered(self.client.change_password(&token, &change), |()| {
                    Answer::PasswordChanged
                })
            }
            Job::DeleteAccount(password) => self.delete(&token, &password),
            other => unreachable_job(&other),
        };
        if matches!(&answer, Answer::Failed(error) if error.signed_out()) {
            self.forget();
        }
        answer
    }

    fn delete(&mut self, token: &Secret, password: &Secret) -> Answer {
        let deleted = self.client.delete_account(token, password);
        if deleted.is_ok() {
            self.forget();
        }
        answered(deleted, |()| Answer::Deleted)
    }

    /// Keep `token` and answer `answer`, saying where it is kept.
    fn signed_in_with(&mut self, token: Secret, answer: Answer) -> Outcome {
        let keeping = self.keep(token);
        Outcome {
            answer,
            keeping: Some(keeping),
        }
    }

    /// End the session `token` opened, for a sign-in nobody wants; a failure is only logged.
    fn drop_session(&self, token: &Secret) {
        let ended = self.client.sign_out(token);
        if let Err(error) = &ended
            && !token_refused(&ended)
        {
            tracing::warn!(target: "orin::account", code = error.code(), "The service didn't hear the sign-out");
        }
    }
}

fn answered<T>(result: Result<T, AccountError>, answer: impl FnOnce(T) -> Answer) -> Answer {
    result.map_or_else(Answer::Failed, answer)
}

/// The jobs [`Worker::run`] hands elsewhere never reach [`Worker::with_token`].
fn unreachable_job(job: &Job) -> Answer {
    tracing::error!(target: "orin::account", call = job.call().key(), "A request reached the wrong handler");
    Answer::Failed(AccountError::Unreadable)
}
