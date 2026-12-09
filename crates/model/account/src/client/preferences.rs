// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:34.041881
//+ Revised: 	2026/11/30 03:59:34.041881
// -----------------------------------------------------------------------------

//! The preferences' routes: the account's document under its revision, saved with `If-Match` so
//! a computer that saves over a newer revision gets that one back (412) to merge with.

use super::{
    AccountClient, Call, Method,
    answer::{expect_empty, expect_json},
};
use crate::{error::AccountError, preferences::Stored, secret::Secret};
use serde::Deserialize;
use serde_json::Value;

const PREFERENCES: &str = "/v1/preferences";
const STALE: u16 = 412;

/// What a save came to.
#[derive(Clone, Debug, PartialEq)]
pub enum Saved {
    /// Saved as this revision.
    Revision(u64),
    /// Another computer saved first: its document, to merge with.
    Stale(Stored),
}

#[derive(Deserialize)]
struct Wire {
    revision: u64,
    document: Option<Value>,
}

impl From<Wire> for Stored {
    fn from(wire: Wire) -> Self {
        Self {
            revision: wire.revision,
            document: wire.document,
        }
    }
}

#[derive(Deserialize)]
struct Revision {
    revision: u64,
}

#[derive(Deserialize)]
struct StaleAnswer {
    current: Wire,
}

impl AccountClient {
    /// `GET /v1/preferences`: revision 0 and no document before any computer saved one.
    pub fn preferences(&self, token: &Secret) -> Result<Stored, AccountError> {
        let call = Call::new(Method::Get, PREFERENCES).token(token);
        expect_json::<Wire>(self.send(call)?, 200).map(Stored::from)
    }

    /// `PUT /v1/preferences` over `revision`.
    pub fn save_preferences(
        &self,
        token: &Secret,
        revision: u64,
        document: &Value,
    ) -> Result<Saved, AccountError> {
        let call = Call::new(Method::Put, PREFERENCES)
            .token(token)
            .header("If-Match", revision.to_string())
            .body(document.clone());
        let reply = self.send(call)?;
        if reply.status == STALE {
            let Ok(stale) = serde_json::from_slice::<StaleAnswer>(&reply.body) else {
                return Err(reply.refusal());
            };
            return Ok(Saved::Stale(stale.current.into()));
        }
        expect_json::<Revision>(reply, 200).map(|saved| Saved::Revision(saved.revision))
    }

    /// `DELETE /v1/preferences`: the account's document is emptied.
    pub fn delete_preferences(&self, token: &Secret) -> Result<(), AccountError> {
        let call = Call::new(Method::Delete, PREFERENCES).token(token);
        expect_empty(self.send(call)?, 204)
    }
}
