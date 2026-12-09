// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:42.022422
//+ Revised: 	2026/11/30 03:59:37.618451
// -----------------------------------------------------------------------------

//! The profile's routes: the display name, and the picture, sent as the PNG the app made and
//! fetched with `If-None-Match`, so a picture this computer has already costs a 304.

use super::{
    AccountClient, Call, Method,
    answer::{expect_empty, expect_json},
};
use crate::{error::AccountError, picture::MAX_PNG, secret::Secret, wire::Account};
use serde_json::json;

const PICTURE: &str = "/v1/account/picture";
/// A picture's answer may be the whole PNG.
const PICTURE_ANSWER: u64 = MAX_PNG as u64 + 1024;
const NOT_MODIFIED: u16 = 304;

/// A fetched picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fetched {
    /// The revision named in `If-None-Match` is still the account's.
    NotModified,
    /// The picture, and the revision its `ETag` names.
    Picture { revision: u64, png: Vec<u8> },
}

impl AccountClient {
    /// `PATCH /v1/account`: the display name, or `None` to show the username again.
    pub fn rename(
        &self,
        token: &Secret,
        display_name: Option<&str>,
    ) -> Result<Account, AccountError> {
        let call = Call::new(Method::Patch, "/v1/account")
            .token(token)
            .body(json!({"display_name": display_name}));
        expect_json(self.send(call)?, 200)
    }

    /// `PUT /v1/account/picture`: the account with its new picture revision.
    pub fn upload_picture(&self, token: &Secret, png: &[u8]) -> Result<Account, AccountError> {
        let call = Call::new(Method::Put, PICTURE)
            .token(token)
            .png(png.to_vec());
        expect_json(self.send(call)?, 200)
    }

    /// `GET /v1/account/picture`, saying which revision this computer has when it has one.
    pub fn picture(&self, token: &Secret, cached: Option<u64>) -> Result<Fetched, AccountError> {
        let mut call = Call::new(Method::Get, PICTURE)
            .token(token)
            .limit(PICTURE_ANSWER);
        if let Some(revision) = cached {
            call = call.header("If-None-Match", format!("\"{revision}\""));
        }
        let reply = self.send(call)?;
        match reply.status {
            NOT_MODIFIED => Ok(Fetched::NotModified),
            200 => {
                let revision = reply
                    .etag
                    .as_deref()
                    .and_then(revision_of)
                    .ok_or(AccountError::Unreadable)?;
                Ok(Fetched::Picture {
                    revision,
                    png: reply.body,
                })
            }
            _ => Err(reply.refusal()),
        }
    }

    /// `DELETE /v1/account/picture`.
    pub fn delete_picture(&self, token: &Secret) -> Result<(), AccountError> {
        let call = Call::new(Method::Delete, PICTURE).token(token);
        expect_empty(self.send(call)?, 204)
    }
}

/// The revision an `ETag` names: `"7"`, or a weak `W/"7"`.
fn revision_of(etag: &str) -> Option<u64> {
    etag.trim_start_matches("W/").trim_matches('"').parse().ok()
}

#[cfg(test)]
mod tests {
    use super::revision_of;

    #[test]
    fn unit_the_revision_is_read_from_a_strong_or_weak_etag() {
        assert_eq!(revision_of("\"7\""), Some(7));
        assert_eq!(revision_of("W/\"12\""), Some(12));
        assert_eq!(revision_of("\"seven\""), None);
    }
}
