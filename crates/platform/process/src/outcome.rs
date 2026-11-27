// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:56:52.171115
//+ Revised: 	2026/11/25 19:51:01.097728
// -----------------------------------------------------------------------------

//! Running work that must report back even when it panics.
//!
//! A pool thread survives a panicking job, but whoever waits for that job's answer would wait
//! forever. Doesn't own: the answer; the caller turns [`Panicked`] into its own error.

use std::panic::{AssertUnwindSafe, catch_unwind};

/// The work panicked; the panic itself is in the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Panicked;

impl std::fmt::Display for Panicked {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the operation stopped unexpectedly")
    }
}

impl std::error::Error for Panicked {}

/// `work`'s result, or [`Panicked`], logged as `what`.
pub fn outcome<T>(what: &'static str, work: impl FnOnce() -> T) -> Result<T, Panicked> {
    catch_unwind(AssertUnwindSafe(work)).map_err(|_| {
        tracing::error!(target: "orin::background", what, "Background operation panicked");
        Panicked
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_a_result_comes_back_and_a_panic_becomes_an_error() {
        assert_eq!(outcome("sum", || 2 + 2), Ok(4));
        let failed: Result<(), _> = outcome("failing", || panic!("failure under test"));
        assert_eq!(failed, Err(Panicked));
    }
}
