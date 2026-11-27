// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 13:42:28.148066
//+ Revised: 	2026/11/25 19:51:02.550917
// -----------------------------------------------------------------------------

//! The worker pool: jobs run at once, the queue is bounded, and a panicking job costs no thread.

use orin_process::background::Workers;
use std::{sync::mpsc, time::Duration};

#[test]
fn integration_workers_run_concurrently_and_refuse_jobs_after_shutdown() {
    let mut workers = Workers::new(2, 2).unwrap();
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel();
    workers
        .submit(move || {
            started.send(()).unwrap();
            released.recv().unwrap();
        })
        .unwrap();
    starts.recv_timeout(Duration::from_secs(5)).unwrap();
    let (other, completed) = mpsc::channel();
    workers.submit(move || other.send(42).unwrap()).unwrap();
    assert_eq!(completed.recv_timeout(Duration::from_secs(5)).unwrap(), 42);
    release.send(()).unwrap();
    workers.shutdown();
    assert!(workers.submit(|| {}).is_err());
    workers.shutdown();
}

#[test]
fn integration_busy_worker_queue_is_bounded_and_recovers_after_a_panicking_job() {
    let mut workers = Workers::new(1, 1).unwrap();
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel();
    workers
        .submit(move || {
            started.send(()).unwrap();
            released.recv().unwrap();
        })
        .unwrap();
    starts.recv_timeout(Duration::from_secs(5)).unwrap();
    let (panicking, panics) = mpsc::channel();
    workers
        .submit(move || {
            panicking.send(()).unwrap();
            panic!("intentional worker failure");
        })
        .unwrap();
    assert!(workers.submit(|| {}).is_err());
    release.send(()).unwrap();
    panics.recv_timeout(Duration::from_secs(5)).unwrap();
    let (recovered, recovery) = mpsc::channel();
    workers.submit(move || recovered.send(42).unwrap()).unwrap();
    assert_eq!(recovery.recv_timeout(Duration::from_secs(5)).unwrap(), 42);
    workers.shutdown();
}
