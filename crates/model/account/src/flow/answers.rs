// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:57.882697
//+ Revised: 	2026/11/30 03:59:37.763359
// -----------------------------------------------------------------------------

//! What each answer does to the state.

use super::{Call, Flow, Notice, Phase};
use crate::{
    error::AccountError,
    worker::{Answer, Keeping},
};

impl Flow {
    /// `answer` to the running `call`.
    pub(super) fn apply(&mut self, call: Call, answer: Answer) {
        match answer {
            Answer::WithCode { account, code } => {
                self.username = Some(account.username);
                self.code = Some(code);
                self.sessions = None;
                self.phase = Phase::RecoveryCode;
            }
            Answer::SignedIn(account) | Answer::Checked(account) => {
                self.username = Some(account.username);
                self.phase = Phase::SignedIn;
            }
            Answer::Sessions(sessions) => {
                self.sessions = Some(sessions);
                self.phase = Phase::SignedIn;
            }
            // The service ended every other session.
            Answer::OthersSignedOut | Answer::PasswordChanged => {
                if let Some(sessions) = &mut self.sessions {
                    sessions.retain(|session| session.current);
                }
                self.phase = Phase::SignedIn;
            }
            Answer::SignedOut | Answer::Deleted => self.signed_out(None),
            Answer::NoToken => self.signed_out(Some(Notice::NotKept)),
            Answer::Cancelled => self.phase = self.resting,
            Answer::Failed(error) => self.failed(call, error),
        }
    }

    fn failed(&mut self, call: Call, error: AccountError) {
        if error.signed_out() {
            self.signed_out(Some(Notice::SignedOutElsewhere));
            return;
        }
        let unreachable = matches!(error, AccountError::Unreachable(_));
        self.phase = if call == Call::Check && unreachable {
            Phase::Unreachable
        } else {
            self.resting
        };
        self.notice = Some(Notice::Failed { call, error });
    }

    pub(super) fn signed_out(&mut self, notice: Option<Notice>) {
        self.username = None;
        self.code = None;
        self.sessions = None;
        self.keeping = Keeping::Stored;
        self.phase = Phase::SignedOut;
        self.notice = notice;
    }
}
