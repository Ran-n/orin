// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:00.612999
//+ Revised: 	2026/11/30 03:59:39.964977
// -----------------------------------------------------------------------------

//! Which service the account asks, where its sign-in is kept, and what this computer is called
//! there.

use orin_account::{Endpoint, PictureCache, credential_service, rules};
use orin_credentials::{CredentialStore, SystemStore, file::FileStore, memory::MemoryStore};
use std::sync::Arc;

/// Everything the account's requests need from outside.
#[derive(Clone)]
pub struct AccountService {
    pub endpoint: Endpoint,
    pub store: Arc<dyn CredentialStore>,
    /// The name the signed-in devices list shows for this computer.
    pub device_name: String,
    /// Where the picture is kept between runs; none when the system has no cache folder.
    pub cache: Option<PictureCache>,
}

impl AccountService {
    /// The service this build asks, the system's credential store, and the computer's name.
    pub fn system() -> Self {
        Self {
            endpoint: Endpoint::current(),
            store: Arc::new(SystemStore::new(credential_service())),
            device_name: rules::device_name(&computer_name()),
            cache: PictureCache::system(),
        }
    }

    /// For the UI test driver: the stand-in `ORIN_ACCOUNT_SERVICE` names (in either build), a
    /// store that is never the user's (the file `ORIN_TEST_CREDENTIALS` names in the test's scratch
    /// folder, so a second launch is still signed in, else memory), a cache folder of its own
    /// (`ORIN_TEST_CACHE`, else none), and a name of its own, so no capture shows the computer's.
    pub fn for_test_driver() -> Self {
        let store: Arc<dyn CredentialStore> = match std::env::var_os("ORIN_TEST_CREDENTIALS") {
            Some(path) => Arc::new(FileStore::new(path)),
            None => Arc::new(MemoryStore::default()),
        };
        Self {
            endpoint: Endpoint::for_test_driver(),
            store,
            device_name: "Test computer".into(),
            cache: std::env::var_os("ORIN_TEST_CACHE").map(PictureCache::new),
        }
    }
}

/// The computer's name, as the system calls it.
fn computer_name() -> String {
    let variable = if cfg!(windows) {
        "COMPUTERNAME"
    } else {
        "HOSTNAME"
    };
    std::env::var(variable)
        .ok()
        .filter(|name| !name.trim().is_empty())
        .or_else(host_file)
        .unwrap_or_else(|| default_name().to_owned())
}

/// `/etc/hostname`, where Linux keeps it when the shell doesn't say.
fn host_file() -> Option<String> {
    (!cfg!(windows))
        .then(|| std::fs::read_to_string("/etc/hostname").ok())
        .flatten()
}

fn default_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "Mac"
    } else if cfg!(windows) {
        "Windows computer"
    } else {
        "Linux computer"
    }
}
