// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.814979
//+ Revised: 	2026/11/30 03:59:35.814979
// -----------------------------------------------------------------------------

//! The profile's steps in the window: choosing or dropping a picture, removing it, the display
//! name, Retry, and each answer; the face the avatar draws; and the profile following the
//! sign-in (a new account's name and picture fetched, everything forgotten on signing out).

use super::OrinAccount;
use crate::{
    avatar::{Busy, Face},
    folders::pick_file,
    shared::SharedAccess,
};
use gpui::{AsyncApp, Context, WeakEntity};
use orin_account::{
    Profile, ProfileAnswer, ProfileCall, ProfileJob, ProfileOutcome, profile, wire::Account,
};
use std::path::PathBuf;

const PICKER_FAILED: &str =
    "The file picker could not open. Try again, or drop a picture on the avatar.";

impl OrinAccount {
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// The name the account shows: its display name, else its username; none signed out.
    pub fn shown_name(&self) -> Option<&str> {
        if !self.flow.signed_in() {
            return None;
        }
        self.profile.display_name().or(self.flow.username())
    }

    /// What the avatar draws.
    pub fn face(&self) -> Face<'_> {
        let Some(username) = self.flow.username().filter(|_| self.flow.signed_in()) else {
            return Face::SignedOut;
        };
        match self.profile.picture() {
            Some(picture) => Face::Picture(picture),
            None => Face::Letter {
                letter: profile::initial(self.profile.display_name(), username),
                username,
            },
        }
    }

    /// Whether a change of the picture is being sent, so the avatar shows its ring.
    pub fn picture_busy(&self) -> Busy {
        match self.profile.busy() {
            Some(ProfileCall::Prepare | ProfileCall::Upload | ProfileCall::Remove) => Busy::Sending,
            _ => Busy::No,
        }
    }

    /// "Choose picture…": the system's file picker, then the chosen file as a drop would be.
    pub fn choose_picture(&mut self, cx: &mut Context<Self>) {
        if self.closing(cx) || self.profile.busy().is_some() {
            return;
        }
        let picked = pick_file("Choose picture", cx);
        cx.spawn(async move |account: WeakEntity<Self>, cx: &mut AsyncApp| {
            let picked = picked.await;
            let taken = account.update(cx, |account, cx| match picked {
                Ok(Some(path)) => account.take_picture(path, cx),
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(target: "orin::account", %error, "The picture picker failed");
                    account.fail(PICKER_FAILED, cx);
                }
            });
            if taken.is_err() {
                tracing::debug!(target: "orin::account", "The window closed while a picture was picked");
            }
        })
        .detach();
    }

    /// A picture chosen or dropped on the avatar: prepared off the window's thread, then shown
    /// and sent.
    pub fn take_picture(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.signed_in_and_open(cx)
            && let Some(job) = self.profile.choose(path)
        {
            self.send_profile(job, cx);
        }
    }

    pub fn remove_picture(&mut self, cx: &mut Context<Self>) {
        if self.signed_in_and_open(cx)
            && let Some(job) = self.profile.remove()
        {
            self.send_profile(job, cx);
            self.remember(cx);
        }
    }

    /// The display name field's text, when Enter or leaving the field saves it.
    pub fn rename(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.signed_in_and_open(cx)
            && let Some(job) = self.profile.rename(text)
        {
            self.send_profile(job, cx);
        }
    }

    pub fn retry_profile(&mut self, cx: &mut Context<Self>) {
        if self.signed_in_and_open(cx)
            && let Some(job) = self.profile.retry()
        {
            self.send_profile(job, cx);
        }
    }

    pub fn dismiss_profile(&mut self, cx: &mut Context<Self>) {
        self.profile.dismiss();
        cx.notify();
    }

    /// The answer of a profile request sent at `generation`, and the next request it needs.
    pub fn profile_answered(
        &mut self,
        generation: u64,
        outcome: ProfileOutcome,
        cx: &mut Context<Self>,
    ) {
        let refused = match &outcome.answer {
            ProfileAnswer::Failed(error) => error.signed_out(),
            ProfileAnswer::NoToken => true,
            _ => false,
        };
        if refused && generation == self.profile.generation() {
            // The worker forgot the sign-in and the picture; the window follows.
            self.flow.signed_out_elsewhere();
            self.profile.signed_out();
            self.follow_sign_out(cx);
        } else if let Some(job) = self.profile.answered(generation, outcome) {
            self.send_profile(job, cx);
        }
        self.remember(cx);
        cx.notify();
    }

    /// After a sign-in request: the account it described is the profile's, and signing out
    /// forgets it.
    pub(super) fn follow_flow(&mut self, account: Option<&Account>, cx: &mut Context<Self>) {
        if !self.flow.signed_in() {
            if self.profile.display_name().is_some()
                || self.profile.revision().is_some()
                || self.profile.picture().is_some()
            {
                self.profile.signed_out();
            }
            return;
        }
        if let Some(job) = account.and_then(|account| self.profile.heard(account)) {
            self.send_profile(job, cx);
        }
    }

    /// Send `job` with the profile's generation; a thread that can't start is said.
    pub(super) fn send_profile(&mut self, job: ProfileJob, cx: &mut Context<Self>) {
        let generation = self.profile.generation();
        let call = job.call();
        let sent = self
            .thread()
            .is_some_and(|thread| thread.send_profile(generation, job));
        if !sent {
            tracing::error!(target: "orin::account", call = call.key(), "A profile request couldn't be sent");
            let failed = ProfileOutcome {
                call,
                answer: ProfileAnswer::Failed(orin_account::AccountError::Unreadable),
                cache: orin_account::profile::CacheState::Fine,
            };
            self.profile.answered(generation, failed);
            self.fail(super::NO_THREAD, cx);
        }
        cx.notify();
    }

    fn signed_in_and_open(&self, cx: &Context<Self>) -> bool {
        self.flow.signed_in() && !self.closing(cx)
    }
}
