/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:09:57.281175
+ Revised: 	2026/12/02 16:35:25.573927
*/

//! The warnings and errors the model cache and the model probes write. Kept in a test binary of
//! their own: a callsite first hit by another test's thread, before a subscriber exists, would
//! stay silent here.

use orin_agents::{ModelCache, model_cache::MODEL_CACHE_FILE};
use std::{
    io,
    sync::{Arc, Mutex, OnceLock},
};

/// Log text written into memory, so a test can read what was logged.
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

/// Everything logged in this test binary, by any thread: probes log from threads of their own.
fn log() -> &'static Arc<Mutex<Vec<u8>>> {
    static LOG: OnceLock<Arc<Mutex<Vec<u8>>>> = OnceLock::new();
    LOG.get_or_init(|| {
        let output = Arc::new(Mutex::new(Vec::new()));
        let writer = Captured(output.clone());
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::set_global_default(subscriber).unwrap();
        output
    })
}

/// What was logged up to the end of `work`, by it and by any test running beside it.
fn logged(work: impl FnOnce()) -> String {
    let output = log();
    work();
    String::from_utf8(output.lock().unwrap().clone()).unwrap()
}

#[test]
fn integration_a_corrupt_model_cache_is_replaced_with_a_warning() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join(MODEL_CACHE_FILE);
    std::fs::write(&path, b"[1, 2").unwrap();
    let said = logged(|| {
        ModelCache::load(&path).unwrap();
    });
    assert!(
        said.contains("WARN orin::agents: model cache unreadable"),
        "{said}"
    );
}

#[cfg(feature = "agent-fixture")]
#[test]
fn integration_a_probe_that_hangs_is_logged_as_an_error() {
    use orin_agents::{ProbeCommand, ProbeSessions, Provider, model_probe};
    let mut command = Provider::Codex.stand_in(env!("CARGO_BIN_EXE_orin-acp-fixture").as_ref());
    command.env("ORIN_ACP_FIXTURE_MODE", "silent-session");
    let engines = vec![(Provider::Codex, ProbeCommand::Program(command))];
    let limit = std::time::Duration::from_millis(300);
    let said = logged(|| {
        model_probe::probe_all(engines, &ProbeSessions::default(), limit);
    });
    assert!(
        said.contains("ERROR orin::agents: model probe failed"),
        "{said}"
    );
}
