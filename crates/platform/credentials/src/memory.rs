// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:00.103285
//+ Revised: 	2026/11/29 23:28:00.103285
// -----------------------------------------------------------------------------

//! A store in memory, for tests and the UI test driver: never the user's own store.

use super::{CredentialStore, StoreError};
use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
};

/// Whether the stand-in acts as a working store or as a system without one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    Available,
    Unavailable,
}

/// Secrets in a map, gone when it is dropped.
#[derive(Debug)]
pub struct MemoryStore {
    secrets: Mutex<HashMap<String, String>>,
    availability: Availability,
}

impl MemoryStore {
    pub fn new(availability: Availability) -> Self {
        Self {
            secrets: Mutex::default(),
            availability,
        }
    }

    fn available(&self) -> Result<(), StoreError> {
        match self.availability {
            Availability::Available => Ok(()),
            Availability::Unavailable => Err(StoreError::Unavailable("a test said so".into())),
        }
    }

    fn with<T>(
        &self,
        work: impl FnOnce(&mut HashMap<String, String>) -> T,
    ) -> Result<T, StoreError> {
        self.available()?;
        let mut secrets = self.secrets.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(work(&mut secrets))
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new(Availability::Available)
    }
}

impl CredentialStore for MemoryStore {
    fn read(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.with(|secrets| secrets.get(key).cloned())
    }

    fn write(&self, key: &str, secret: &str) -> Result<(), StoreError> {
        self.with(|secrets| {
            secrets.insert(key.to_owned(), secret.to_owned());
        })
    }

    fn delete(&self, key: &str) -> Result<(), StoreError> {
        self.with(|secrets| {
            secrets.remove(key);
        })
    }
}
