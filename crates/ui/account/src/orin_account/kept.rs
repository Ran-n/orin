// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.736293
//+ Revised: 	2026/11/30 03:59:35.736293
// -----------------------------------------------------------------------------

//! What the settings keep of the account while the sign-in is kept, so the next start draws it
//! before any request.

use super::OrinAccount;
use crate::shared::SharedAccess;
use gpui::Context;

impl OrinAccount {
    /// Keep the username, display name and picture revision in the settings while the sign-in
    /// is kept, so the next start draws the account.
    pub(super) fn remember(&mut self, cx: &mut Context<Self>) {
        let username = self.flow.remembered().map(str::to_owned);
        let kept = username.is_some();
        let display_name = self
            .profile
            .display_name()
            .filter(|_| kept)
            .map(str::to_owned);
        let picture_revision = self.profile.revision().filter(|_| kept);
        let account = &self.settings(cx).account;
        let unchanged = account.username == username
            && account.display_name == display_name
            && account.picture_revision == picture_revision;
        if !unchanged {
            self.change_settings(cx, |settings| {
                settings.account.username = username;
                settings.account.display_name = display_name;
                settings.account.picture_revision = picture_revision;
            });
        }
    }
}
