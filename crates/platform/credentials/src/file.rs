// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:00:23.121482
//+ Revised: 	2026/11/30 01:00:23.121482
// -----------------------------------------------------------------------------

//! A store in one JSON file, for the UI test driver only: its runs keep a sign-in in their scratch
//! folder, so a second launch of the same test finds it, and never touch the user's store. Orin
//! itself never writes a secret to a file: only `--test-driver` with `ORIN_TEST_CREDENTIALS` uses it.

use super::{CredentialStore, StoreError};
use std::{
    collections::BTreeMap,
    fs, io,
    path::PathBuf,
    sync::{Mutex, PoisonError},
};

/// Secrets in a file, `{key: secret}`.
#[derive(Debug)]
pub struct FileStore {
    path: PathBuf,
    /// One change at a time, so two writers don't lose each other's key.
    lock: Mutex<()>,
}

impl FileStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            lock: Mutex::default(),
        }
    }

    fn load(&self) -> Result<BTreeMap<String, String>, StoreError> {
        match fs::read_to_string(&self.path) {
            Ok(text) => serde_json::from_str(&text).map_err(|error| failed(&error)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
            Err(error) => Err(failed(&error)),
        }
    }

    fn change(&self, work: impl FnOnce(&mut BTreeMap<String, String>)) -> Result<(), StoreError> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut secrets = self.load()?;
        work(&mut secrets);
        let text = serde_json::to_string(&secrets).map_err(|error| failed(&error))?;
        fs::write(&self.path, text).map_err(|error| failed(&error))
    }
}

fn failed(error: &dyn std::error::Error) -> StoreError {
    StoreError::Failed(error.to_string())
}

impl CredentialStore for FileStore {
    fn read(&self, key: &str) -> Result<Option<String>, StoreError> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(self.load()?.remove(key))
    }

    fn write(&self, key: &str, secret: &str) -> Result<(), StoreError> {
        self.change(|secrets| {
            secrets.insert(key.to_owned(), secret.to_owned());
        })
    }

    fn delete(&self, key: &str) -> Result<(), StoreError> {
        self.change(|secrets| {
            secrets.remove(key);
        })
    }
}
