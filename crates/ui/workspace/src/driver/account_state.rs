// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:01.725843
//+ Revised: 	2026/11/30 03:59:41.756131
// -----------------------------------------------------------------------------

//! The Orin account as the test driver reads it: its state, the username and the last notice's
//! code, and the profile: the display name, the picture's revision and what is being sent. Never
//! a password, token or recovery code: only whether a code is being shown.

use crate::{shared::SharedAccess, workspace::Workspace};
use gpui::App;
use orin_account::{Keeping, Notice, ProfileCall, profile::ProfileNotice};
use serde_json::{Value, json};

impl Workspace {
    pub(super) fn orin_account_state(&self, cx: &App) -> Value {
        let account = self.orin_account.read(cx);
        let (flow, profile) = (account.flow(), account.profile());
        let face = match account.face() {
            crate::avatar::Face::SignedOut => "signed_out",
            crate::avatar::Face::Letter { .. } => "letter",
            crate::avatar::Face::Picture(_) => "picture",
        };
        json!({"orin_account": {
            "state": flow.phase().key(),
            "username": flow.username(),
            "signed_in": flow.signed_in(),
            "kept": flow.keeping() == Keeping::Stored,
            "error": flow.notice().map(Notice::code),
            "code_shown": flow.code().is_some(),
            "devices": flow.sessions().map(<[_]>::len),
            "display_name": profile.display_name(),
            "shown_name": account.shown_name(),
            "face": face,
            "picture_revision": profile.picture().and_then(|picture| picture.revision),
            "profile_busy": profile.busy().map(ProfileCall::key),
            "profile_error": profile.notice().map(ProfileNotice::code),
            "profile_retry": profile.can_retry(),
            "sync": account.syncer().status().key(),
            "sync_on": self.settings(cx).account.sync,
            "sync_notice": account.syncer().notice(self.settings(cx)).is_some(),
            "sync_revision": self.settings(cx).account.revision,
        }})
    }
}
