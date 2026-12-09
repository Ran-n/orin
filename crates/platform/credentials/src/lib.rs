// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:00.028650
//+ Revised: 	2026/11/30 01:00:26.037732
// -----------------------------------------------------------------------------

//! Secrets Orin keeps between runs, in the system's credential store, never in a file of its own:
//! Windows Credential Manager, the macOS Keychain, or the Secret Service on Linux.
//!
//! [`CredentialStore`] is the seam: [`SystemStore`] is the real one; [`memory::MemoryStore`] keeps
//! them in memory, for the tests and the UI test driver, which never touch the user's store, and
//! [`file::FileStore`] in a file of the test driver's scratch folder, so a test can start Orin again
//! still signed in.

pub mod file;
pub mod memory;
mod system;

pub use system::SystemStore;

/// Why the store couldn't do what was asked.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    /// This system has no store Orin can use (no Secret Service running, for one).
    #[error("the system's credential store isn't available ({0})")]
    Unavailable(String),
    /// The store is there but refused or failed.
    #[error("the system's credential store failed ({0})")]
    Failed(String),
}

/// Where secrets are kept: one secret per `key`, read, written over or deleted.
pub trait CredentialStore: Send + Sync {
    /// The secret under `key`, or `None` when there is none.
    fn read(&self, key: &str) -> Result<Option<String>, StoreError>;
    /// Keep `secret` under `key`, replacing what was there.
    fn write(&self, key: &str, secret: &str) -> Result<(), StoreError>;
    /// Forget `key`; forgetting one that isn't there succeeds.
    fn delete(&self, key: &str) -> Result<(), StoreError>;
}
