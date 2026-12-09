// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.107125
//+ Revised: 	2026/11/30 03:59:35.107125
// -----------------------------------------------------------------------------

//! What a test reads of and sets on an account: its profile and its synced preferences, as
//! another computer would have left them.

use super::FakeService;
use serde_json::Value;

impl FakeService {
    /// The display name `username` has now.
    pub fn display_name(&self, username: &str) -> Option<String> {
        self.state()
            .accounts
            .get(username)
            .and_then(|account| account.display_name.clone())
    }

    /// The picture `username` has now: its revision and PNG.
    pub fn picture(&self, username: &str) -> Option<(u64, Vec<u8>)> {
        self.state()
            .accounts
            .get(username)
            .and_then(|account| account.picture.clone())
    }

    /// Give `username` a display name and a picture, as another computer would.
    pub fn set_profile(&self, username: &str, display_name: Option<&str>, png: Option<Vec<u8>>) {
        let mut state = self.state();
        let Some(account) = state.accounts.get_mut(username) else {
            return;
        };
        account.display_name = display_name.map(str::to_owned);
        account.picture = png.map(|png| {
            account.revisions += 1;
            (account.revisions, png)
        });
    }

    /// The preferences `username` has now: their revision and document.
    pub fn preferences(&self, username: &str) -> (u64, Option<Value>) {
        self.state()
            .accounts
            .get(username)
            .map_or((0, None), |account| account.preferences.clone())
    }

    /// Save `document` as `username`'s preferences, as another computer would.
    pub fn set_preferences(&self, username: &str, document: Value) {
        let mut state = self.state();
        if let Some(account) = state.accounts.get_mut(username) {
            account.preferences = (account.preferences.0 + 1, Some(document));
        }
    }
}
