// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 15:40:35.702642
//+ Revised: 	2026/11/18 16:01:24.492221
// -----------------------------------------------------------------------------

//! The log line each account check writes. Kept in its own test binary: a callsite first hit by
//! another test's thread, before this subscriber exists, would stay silent here.

use orin_agents::{
    Provider,
    accounts::{self, Environment, SignIn},
};
use std::{
    io,
    path::Path,
    sync::{Arc, Mutex},
};
use tempfile::TempDir;

/// Log text written into memory, so a test can read what the check logged.
#[derive(Clone)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A search path that holds no agent CLIs.
fn empty_environment(folder: &Path) -> Environment {
    Environment {
        path: Some(folder.as_os_str().to_owned()),
        home: Some(folder.to_owned()),
        gemini_api_key: false,
    }
}

#[test]
fn integration_each_check_is_logged_with_its_agent_and_whether_its_cli_is_installed() {
    let folder = TempDir::new().unwrap();
    let output = Arc::new(Mutex::new(Vec::new()));
    let writer = Captured(output.clone());
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    let account = tracing::subscriber::with_default(subscriber, || {
        accounts::check(Provider::Gemini, &empty_environment(folder.path()))
    });
    let logged = String::from_utf8(output.lock().unwrap().clone()).unwrap();
    assert_eq!(account.sign_in, SignIn::NoCli);
    assert!(logged.contains("agent account checked"), "{logged}");
    assert!(logged.contains("Gemini CLI"), "{logged}");
    assert!(logged.contains("installed=false"), "{logged}");
}
