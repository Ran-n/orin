// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:47.305115
//+ Revised: 	2026/11/28 18:11:08.139092
// -----------------------------------------------------------------------------

//! Listing and stopping the processes of a session, with real processes.

use super::*;

#[test]
fn integration_a_session_lists_its_running_processes_and_leaves_out_exited_ones() {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "sleep 30 & wait"]);
    configure(&mut command);
    let mut child = command.spawn().unwrap();
    let tree = ProcessTree::attach_child(&child).unwrap();
    let leader = libc::pid_t::try_from(child.id()).unwrap();
    let own = libc::pid_t::try_from(std::process::id()).unwrap();
    let listed = tree.live_session_processes().unwrap();
    assert!(listed.contains(&leader), "{listed:?}");
    assert!(
        !listed.contains(&own),
        "another session's process is left out"
    );
    tree.terminate().unwrap();
    // Killed but not reaped: a zombie until the wait below, so no longer running.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while tree.live_session_processes().unwrap().contains(&leader) {
        assert!(std::time::Instant::now() < deadline, "still listed");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    child.wait().unwrap();
}

#[test]
fn unit_a_reused_leader_id_is_never_signalled() {
    // Our own descendants, left behind by a reaped leader 40: all are stopped.
    assert_eq!(survivors(40, &[41, 42]), Some(&[41, 42][..]));
    assert_eq!(survivors(40, &[]), Some(&[] as &[libc::pid_t]));
    // A live process 40 can't be the reaped leader: the id, and its session, are a stranger's.
    assert_eq!(survivors(40, &[40, 41]), None);
}

#[test]
fn integration_terminate_after_reaping_stops_survivors_without_a_group_signal() {
    // The leader exits at once and leaves a child behind in its session.
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "sleep 30 &"]);
    configure(&mut command);
    let mut child = command.spawn().unwrap();
    let tree = ProcessTree::attach_child(&child).unwrap();
    child.wait().unwrap();
    tree.leader_reaped();
    assert_eq!(tree.live_session_processes().unwrap().len(), 1);
    tree.terminate().unwrap();
    // The survivor is killed and adopted by init; give its exit a moment to be seen.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !tree.live_session_processes().unwrap().is_empty() {
        assert!(
            std::time::Instant::now() < deadline,
            "the survivor is still running"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    // With nothing left, stopping again signals nobody and succeeds.
    tree.terminate().unwrap();
}

#[test]
fn regression_a_refused_group_signal_leaves_stopping_to_each_member() {
    // macOS answered EPERM for a group whose last members exited after being listed.
    let refused = io::Error::from_raw_os_error(libc::EPERM);
    assert!(group_outcome(Err(refused)).is_ok());
    let other = io::Error::from_raw_os_error(libc::EINVAL);
    assert!(group_outcome(Err(other)).is_err());
    assert!(group_outcome(Ok(())).is_ok());
}

#[test]
fn unit_signal_treats_a_missing_process_as_stopped() {
    // pid_t::MAX is never a real process id.
    assert!(signal(libc::pid_t::MAX).is_ok());
}

#[test]
fn integration_terminate_stops_a_running_session_and_tolerates_an_exited_one() {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "sleep 30 & wait"]);
    configure(&mut command);
    let mut child = command.spawn().unwrap();
    let tree = ProcessTree::attach_child(&child).unwrap();
    tree.terminate().unwrap();
    child.wait().unwrap();
    // Everything has exited now; stopping it again must not fail on any platform.
    tree.terminate().unwrap();
}
