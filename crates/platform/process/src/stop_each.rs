// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:56:47.265735
//+ Revised: 	2026/11/25 19:51:01.265059
// -----------------------------------------------------------------------------

//! Stopping every process of a list, whatever goes wrong with some of them.
//!
//! Compiled for the tests of every system, since only the loop can go wrong. Doesn't own: finding
//! the processes, or the signal itself (`unix.rs`).

use std::io;

/// Run `stop` on each of `processes`. One that fails doesn't keep the rest from being stopped;
/// the first failure is returned once all have been tried.
pub(crate) fn stop_each(
    processes: &[i32],
    mut stop: impl FnMut(i32) -> io::Result<()>,
) -> io::Result<()> {
    let mut result = Ok(());
    for &process in processes {
        // `and` keeps the first failure; its argument runs whatever came before.
        result = result.and(stop(process));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regression_a_process_that_cannot_be_stopped_does_not_shield_the_next() {
        // Another user's process (`sudo`) refuses the signal; all after it were left running.
        let mut asked = Vec::new();
        let result = stop_each(&[1, 2, 3], |process| {
            asked.push(process);
            match process {
                1 => Err(io::Error::from(io::ErrorKind::PermissionDenied)),
                2 => Err(io::Error::other("a later failure")),
                _ => Ok(()),
            }
        });
        assert_eq!(asked, [1, 2, 3]);
        let first = result.unwrap_err();
        assert_eq!(first.kind(), io::ErrorKind::PermissionDenied);
    }

    #[test]
    fn unit_stopping_every_process_succeeds_when_each_does() {
        assert!(stop_each(&[1, 2], |_| Ok(())).is_ok());
    }
}
