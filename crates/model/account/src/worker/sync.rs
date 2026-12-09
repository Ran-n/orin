// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.252176
//+ Revised: 	2026/11/30 03:59:35.252176
// -----------------------------------------------------------------------------

//! The preferences' requests on the worker: the document never reaches the log, only the
//! request's name and how it ended.

use super::Worker;
use crate::{
    client::Saved,
    preferences::{SyncAnswer, SyncJob},
};

impl Worker {
    /// Run the preferences request `job`; a refused token signs this computer out.
    pub fn run_sync(&mut self, job: SyncJob) -> SyncAnswer {
        let key = job.key();
        let Some(token) = self.token() else {
            tracing::info!(target: "orin::account", call = key, "Not signed in");
            return SyncAnswer::NoToken;
        };
        let result = match job {
            SyncJob::Fetch => self.client.preferences(&token).map(SyncAnswer::Fetched),
            SyncJob::Save { revision, document } => self
                .client
                .save_preferences(&token, revision, &document)
                .map(|saved| match saved {
                    Saved::Revision(revision) => SyncAnswer::Saved(revision),
                    Saved::Stale(current) => SyncAnswer::Conflict(current),
                }),
            SyncJob::Delete => self
                .client
                .delete_preferences(&token)
                .map(|()| SyncAnswer::Deleted),
        };
        match result {
            Ok(answer) => {
                tracing::info!(target: "orin::account", call = key, "Preferences request done");
                answer
            }
            Err(error) => {
                tracing::warn!(target: "orin::account", call = key, code = error.code(), "Preferences request failed");
                if error.signed_out() {
                    self.forget();
                }
                SyncAnswer::Failed(error)
            }
        }
    }
}
