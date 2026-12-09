// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:00.195643
//+ Revised: 	2026/11/29 23:28:00.195643
// -----------------------------------------------------------------------------

//! The system's own credential store, through `keyring`'s native backends.

use super::{CredentialStore, StoreError};
use keyring::{Entry, Error};

/// The system's credential store, with every secret under one service name.
#[derive(Clone, Debug)]
pub struct SystemStore {
    service: String,
}

impl SystemStore {
    /// Secrets filed under `service` (what the system's own tools list them as).
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }

    fn entry(&self, key: &str) -> Result<Entry, StoreError> {
        Entry::new(&self.service, key).map_err(refused)
    }
}

impl CredentialStore for SystemStore {
    fn read(&self, key: &str) -> Result<Option<String>, StoreError> {
        match self.entry(key)?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(refused(error)),
        }
    }

    fn write(&self, key: &str, secret: &str) -> Result<(), StoreError> {
        self.entry(key)?.set_password(secret).map_err(refused)
    }

    fn delete(&self, key: &str) -> Result<(), StoreError> {
        match self.entry(key)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(refused(error)),
        }
    }
}

/// The store's error as Orin reports it: whether there is a store at all, and the store's own
/// words, which name neither the key's secret nor the user.
fn refused(error: Error) -> StoreError {
    match error {
        Error::NoStorageAccess(_) | Error::PlatformFailure(_) | Error::NoDefaultStore => {
            StoreError::Unavailable(error.to_string())
        }
        other => StoreError::Failed(other.to_string()),
    }
}
