// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 19:42:17.741528
//+ Revised: 	2026/11/27 02:58:40.245206
// -----------------------------------------------------------------------------

//! Stand-ins the UI tests share: a worker pool too busy to take more work, and what a test logged.
//! Built only for tests and with the `test-support` feature.

use crate::background::Workers;
use std::sync::{Arc, Mutex, mpsc};

/// Workers whose one thread is held and whose queue is full, so each job offered is refused as
/// busy until the returned sender is dropped. Drop it before the workers: their shutdown waits
/// for the held job.
pub fn full_workers() -> (Workers, mpsc::Sender<()>) {
    let workers = Workers::new(1, 1).expect("a worker starts");
    let (release, held) = mpsc::channel::<()>();
    let (started, running) = mpsc::channel();
    let hold = move || {
        started.send(()).expect("the test waits");
        assert!(
            held.recv().is_err(),
            "nothing is sent: the sender is only dropped"
        );
    };
    workers.submit(hold).expect("the worker takes it");
    running.recv().expect("the worker runs");
    workers.submit(|| {}).expect("the queue takes one more");
    (workers, release)
}

/// What `run` logged on this thread, as plain text.
pub fn logged(run: impl FnOnce()) -> String {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || Captured(writer.clone()))
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, run);
    let bytes = captured.lock().expect("the log is kept").clone();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Where [`logged`] keeps what was written.
struct Captured(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .expect("the log is kept")
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
