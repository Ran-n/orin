// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:42.456727
//+ Revised: 	2026/11/30 03:59:38.374704
// -----------------------------------------------------------------------------

//! What each answer does to the profile, and the request it leads to.

use super::{
    Before, CacheState, Picture, Profile, ProfileAnswer, ProfileCall, ProfileJob, ProfileNotice,
    ProfileOutcome,
};
use crate::{
    error::{AccountError, Code},
    wire::Account,
};

impl Profile {
    /// The answer of a request started at `generation`, and the next request it needs.
    pub fn answered(&mut self, generation: u64, outcome: ProfileOutcome) -> Option<ProfileJob> {
        if generation != self.generation {
            return None;
        }
        if outcome.cache == CacheState::Failed {
            self.notice = Some(ProfileNotice::NotCached);
        }
        match outcome.answer {
            ProfileAnswer::Prepared(Ok(picture)) => self.prepared(picture),
            ProfileAnswer::Prepared(Err(error)) => {
                self.busy = None;
                self.notice = Some(ProfileNotice::Picture(error));
                None
            }
            ProfileAnswer::Saved(account) => self.saved(&account),
            ProfileAnswer::Removed => {
                self.revision = None;
                self.busy = None;
                None
            }
            ProfileAnswer::Picture(picture) => self.fetched(picture),
            ProfileAnswer::Unchanged => None,
            ProfileAnswer::NoToken => self.failed(outcome.call, None),
            ProfileAnswer::Failed(error) => self.failed(outcome.call, Some(error)),
        }
    }

    /// The prepared picture shows at once and is sent; the one it replaces comes back if that fails.
    fn prepared(&mut self, picture: Picture) -> Option<ProfileJob> {
        self.busy = None;
        let job = ProfileJob::Upload(picture.png.clone());
        let before = Before::Picture(self.picture.replace(picture));
        self.change(job, before)
    }

    fn saved(&mut self, account: &Account) -> Option<ProfileJob> {
        let change = self.busy.take();
        self.display_name.clone_from(&account.display_name);
        if change.is_some_and(|change| change.job.call() == ProfileCall::Upload) {
            self.revision = account.picture_revision;
            if let Some(picture) = &mut self.picture {
                picture.revision = account.picture_revision;
            }
        }
        None
    }

    fn fetched(&mut self, picture: Option<Picture>) -> Option<ProfileJob> {
        // A change on its way decides what shows.
        if self.busy.is_none() {
            self.picture = picture;
        }
        None
    }

    /// A failed request: a change puts back what it replaced and can be retried. A fetch while
    /// the service can't be reached keeps what is drawn, which the card already explains.
    fn failed(&mut self, call: ProfileCall, error: Option<AccountError>) -> Option<ProfileJob> {
        let error = error.unwrap_or(AccountError::Service(Code::MissingToken));
        if call == ProfileCall::Fetch {
            if !matches!(error, AccountError::Unreachable(_)) {
                self.notice = Some(ProfileNotice::Failed { call, error });
            }
            return None;
        }
        if let Some(change) = self.busy.take() {
            match change.before {
                Before::Picture(picture) => self.picture = picture,
                Before::Name(name) => self.display_name = name,
                Before::Nothing => {}
            }
            self.retry = Some(change.job);
        }
        self.notice = Some(ProfileNotice::Failed { call, error });
        None
    }
}
