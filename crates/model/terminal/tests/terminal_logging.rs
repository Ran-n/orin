// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 21:02:49.313918
//+ Revised: 	2026/11/18 13:04:06.010766
// -----------------------------------------------------------------------------

//! A terminal session logs its stop exactly once, however it is stopped.

use std::{
    io::Write,
    sync::{Arc, Mutex},
};

use orin_terminal::Session;

const STOPPED: &str = "terminal session stopped";

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Captured {
    fn count(&self, needle: &str) -> usize {
        String::from_utf8_lossy(&self.0.lock().unwrap())
            .matches(needle)
            .count()
    }
}

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn captured(run: impl FnOnce()) -> Captured {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, run);
    captured
}

#[test]
fn integration_stop_twice_then_drop_logs_the_stop_once() {
    let directory = tempfile::tempdir().unwrap();
    let log = captured(|| {
        let mut session = Session::spawn_shell(directory.path(), 12, 60).unwrap();
        session.stop().unwrap();
        assert!(session.stop().is_ok());
        drop(session);
    });
    assert_eq!(log.count(STOPPED), 1);
}

#[test]
fn integration_drop_without_stop_logs_the_stop_once() {
    let directory = tempfile::tempdir().unwrap();
    let log = captured(|| drop(Session::spawn_shell(directory.path(), 12, 60).unwrap()));
    assert_eq!(log.count(STOPPED), 1);
}
