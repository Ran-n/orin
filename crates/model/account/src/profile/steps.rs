// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:42.364096
//+ Revised: 	2026/11/30 03:59:38.600444
// -----------------------------------------------------------------------------

//! What the user does to the profile, and what the service says of the account, with the request
//! each one sends; the answers are in `answers`.

use super::{Before, Change, Picture, Profile, ProfileCall, ProfileJob, ProfileNotice, face};
use crate::wire::Account;
use std::path::PathBuf;

impl Profile {
    /// The profile the settings remember, for the first frame.
    pub fn remembered(display_name: Option<String>, revision: Option<u64>) -> Self {
        Self {
            display_name,
            revision,
            ..Self::default()
        }
    }

    pub fn display_name(&self) -> Option<&str> {
        self.display_name.as_deref()
    }

    pub fn revision(&self) -> Option<u64> {
        self.revision
    }

    pub fn picture(&self) -> Option<&Picture> {
        self.picture.as_ref()
    }

    /// The change being sent, if one is.
    pub fn busy(&self) -> Option<ProfileCall> {
        self.busy.as_ref().map(|change| change.job.call())
    }

    pub fn notice(&self) -> Option<&ProfileNotice> {
        self.notice.as_ref()
    }

    pub fn can_retry(&self) -> bool {
        self.retry.is_some() && self.busy.is_none()
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The remembered picture from the cache folder, before any request.
    pub fn at_start(&self) -> Option<ProfileJob> {
        self.revision.map(ProfileJob::Cached)
    }

    /// The service described the account: the name and revision it has, and the fetch of a
    /// picture this computer doesn't draw yet.
    pub fn heard(&mut self, account: &Account) -> Option<ProfileJob> {
        let changing = self.busy();
        if changing != Some(ProfileCall::Rename) {
            self.display_name.clone_from(&account.display_name);
        }
        if matches!(
            changing,
            Some(ProfileCall::Prepare | ProfileCall::Upload | ProfileCall::Remove)
        ) {
            return None;
        }
        self.revision = account.picture_revision;
        let shown = self.picture.as_ref().and_then(|picture| picture.revision);
        let drawn = self.picture.is_some() == self.revision.is_some();
        (shown != self.revision || !drawn).then_some(ProfileJob::Fetch {
            revision: self.revision,
            shown,
        })
    }

    /// "Choose picture…" or a drop: the file is made into the PNG the service takes.
    pub fn choose(&mut self, path: PathBuf) -> Option<ProfileJob> {
        self.change(ProfileJob::Prepare(path), Before::Nothing)
    }

    /// "Remove picture": the letter shows at once.
    pub fn remove(&mut self) -> Option<ProfileJob> {
        if self.busy.is_some() || (self.picture.is_none() && self.revision.is_none()) {
            return None;
        }
        let before = Before::Picture(self.picture.take());
        self.change(ProfileJob::Remove, before)
    }

    /// The display name field's `text`, when Enter or leaving it saves; an unchanged name, or one
    /// the service wouldn't take, sends nothing.
    pub fn rename(&mut self, text: &str) -> Option<ProfileJob> {
        let name = face::display_name(text);
        if self.busy.is_some()
            || name == self.display_name
            || face::display_name_problem(text).is_some()
        {
            return None;
        }
        let before = Before::Name(std::mem::replace(&mut self.display_name, name.clone()));
        self.change(ProfileJob::Rename(name), before)
    }

    /// Retry: the failed change, sent again with what it showed shown again.
    pub fn retry(&mut self) -> Option<ProfileJob> {
        if self.busy.is_some() {
            return None;
        }
        let job = self.retry.take()?;
        match &job {
            ProfileJob::Rename(name) => {
                let before = Before::Name(std::mem::replace(&mut self.display_name, name.clone()));
                self.change(job, before)
            }
            ProfileJob::Remove => {
                let before = Before::Picture(self.picture.take());
                self.change(job, before)
            }
            _ => self.change(job, Before::Nothing),
        }
    }

    pub fn dismiss(&mut self) {
        self.notice = None;
    }

    /// This computer signed out: nothing of the account is kept, and late answers are dropped.
    pub fn signed_out(&mut self) {
        *self = Self {
            generation: self.generation + 1,
            ..Self::default()
        };
    }

    pub(super) fn change(&mut self, job: ProfileJob, before: Before) -> Option<ProfileJob> {
        if self.busy.is_some() {
            return None;
        }
        self.notice = None;
        self.retry = None;
        self.busy = Some(Change {
            job: job.clone(),
            before,
        });
        Some(job)
    }
}
