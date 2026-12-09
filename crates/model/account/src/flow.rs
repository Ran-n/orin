// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:57.816544
//+ Revised: 	2026/11/30 03:59:37.910659
// -----------------------------------------------------------------------------

//! The sign-in's states as the card shows them, and every way between them. A request is started
//! only from a state that offers it; while it runs, nothing else starts, and Cancel returns to
//! where it began. Each request has a generation, so the answer of one cancelled (or replaced)
//! comes back to nothing.

mod call;
mod notice;

pub use call::Call;
pub use notice::Notice;

use super::{
    secret::Secret,
    wire::Session,
    worker::{Keeping, Outcome},
};

/// Where the sign-in is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    SignedOut,
    /// A request runs; its answer, or Cancel, ends it.
    Working(Call),
    /// Signed in after registering or recovering: the new code shows until "I saved it".
    RecoveryCode,
    SignedIn,
    /// Signed in, but the service couldn't be reached to check it.
    Unreachable,
}

impl Phase {
    /// Its name in the test driver.
    pub fn key(self) -> &'static str {
        match self {
            Self::SignedOut => "signed_out",
            Self::Working(_) => "working",
            Self::RecoveryCode => "recovery_code",
            Self::SignedIn => "signed_in",
            Self::Unreachable => "unreachable",
        }
    }
}

/// A request that the state doesn't offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    pub call: Call,
    pub phase: Phase,
}

/// The sign-in's state.
#[derive(Clone, Debug)]
pub struct Flow {
    phase: Phase,
    /// Where a running request started, to return to when it fails or is cancelled.
    resting: Phase,
    generation: u64,
    username: Option<String>,
    code: Option<Secret>,
    sessions: Option<Vec<Session>>,
    notice: Option<Notice>,
    keeping: Keeping,
}

mod answers;

impl Flow {
    /// The state at start-up: signed in as `username` when the settings remember one, before any
    /// request.
    pub fn new(username: Option<String>) -> Self {
        let phase = match username {
            Some(_) => Phase::SignedIn,
            None => Phase::SignedOut,
        };
        Self {
            phase,
            resting: phase,
            generation: 0,
            username,
            code: None,
            sessions: None,
            notice: None,
            keeping: Keeping::Stored,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }

    /// The recovery code, while it is shown.
    pub fn code(&self) -> Option<&Secret> {
        self.code.as_ref()
    }

    pub fn sessions(&self) -> Option<&[Session]> {
        self.sessions.as_deref()
    }

    pub fn notice(&self) -> Option<&Notice> {
        self.notice.as_ref()
    }

    pub fn keeping(&self) -> Keeping {
        self.keeping
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Whether this computer is signed in, whatever the card is showing.
    pub fn signed_in(&self) -> bool {
        matches!(
            self.settled(),
            Phase::SignedIn | Phase::RecoveryCode | Phase::Unreachable
        )
    }

    /// The username the settings keep: the one signed in, while the sign-in itself is kept too.
    pub fn remembered(&self) -> Option<&str> {
        let kept = self.keeping == Keeping::Stored;
        self.username().filter(|_| self.signed_in() && kept)
    }

    /// Whether the state offers `call` now.
    pub fn offers(&self, call: Call) -> bool {
        call.offered_in(self.phase)
    }

    /// Start `call`, when the state offers it; the request's generation comes back.
    pub fn start(&mut self, call: Call) -> Result<u64, Refused> {
        if !call.offered_in(self.phase) {
            return Err(Refused {
                call,
                phase: self.phase,
            });
        }
        self.resting = self.phase;
        self.phase = Phase::Working(call);
        self.generation += 1;
        self.notice = None;
        Ok(self.generation)
    }

    /// Give up on the running request: back to where it started, and its answer is dropped.
    pub fn cancel(&mut self) -> bool {
        if !matches!(self.phase, Phase::Working(_)) {
            return false;
        }
        self.phase = self.resting;
        self.generation += 1;
        true
    }

    /// The user saved the recovery code: it is forgotten, and the card shows the account.
    pub fn saved_code(&mut self) -> bool {
        if self.phase != Phase::RecoveryCode {
            return false;
        }
        self.code = None;
        self.phase = Phase::SignedIn;
        true
    }

    /// Another request (the profile's) found the saved sign-in no longer good: signed out, as a
    /// refused check is, and a request still running is dropped.
    pub fn signed_out_elsewhere(&mut self) {
        if self.signed_in() {
            self.generation += 1;
            self.signed_out(Some(Notice::SignedOutElsewhere));
        }
    }

    /// Forget the last notice (the user changed what it was about).
    pub fn dismiss(&mut self) {
        self.notice = None;
    }

    /// Take the answer of the request numbered `generation`. An answer to a request that is no
    /// longer running changes nothing, and says so.
    pub fn answer(&mut self, generation: u64, outcome: Outcome) -> bool {
        let Phase::Working(call) = self.phase else {
            return false;
        };
        if generation != self.generation {
            return false;
        }
        if let Some(keeping) = outcome.keeping {
            self.keeping = keeping;
        }
        self.apply(call, outcome.answer);
        true
    }

    /// The state outside a running request: where it started.
    fn settled(&self) -> Phase {
        match self.phase {
            Phase::Working(_) => self.resting,
            phase => phase,
        }
    }
}

#[cfg(test)]
mod tests;
