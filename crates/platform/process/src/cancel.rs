// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:56:51.776308
//+ Revised: 	2026/11/25 19:51:00.763245
// -----------------------------------------------------------------------------

//! Telling work in progress that it should stop.
//!
//! Each pool thread runs with its pool's flag as the thread's current one, so a command captured
//! anywhere inside a job ends as soon as the pool closes, without every caller passing the flag on.
//! Doesn't own: stopping anything itself; the work checks the flag.

use std::{
    cell::RefCell,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

thread_local! {
    static CURRENT: RefCell<Cancel> = RefCell::default();
}

/// A flag shared by whoever may stop some work and the work itself.
#[derive(Clone, Debug, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn new() -> Self {
        Self::default()
    }

    /// The flag this thread runs under; one nobody can raise outside [`Cancel::scope`].
    pub fn current() -> Self {
        CURRENT.with_borrow(Self::clone)
    }

    /// Ask the work to stop; asking again changes nothing.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    /// Run `work` with this as the thread's current flag, which is put back afterwards, also when
    /// `work` panics.
    pub fn scope<R>(&self, work: impl FnOnce() -> R) -> R {
        let previous = CURRENT.replace(self.clone());
        let _restore = Restore(Some(previous));
        work()
    }
}

/// Puts the thread's earlier flag back when dropped.
struct Restore(Option<Cancel>);

impl Drop for Restore {
    fn drop(&mut self) {
        if let Some(previous) = self.0.take() {
            CURRENT.set(previous);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_a_scope_sets_the_current_flag_and_puts_the_earlier_one_back() {
        let outer = Cancel::new();
        let inner = Cancel::new();
        outer.scope(|| {
            inner.scope(|| inner.cancel());
            assert!(!Cancel::current().is_cancelled(), "the outer flag is back");
            outer.cancel();
            assert!(Cancel::current().is_cancelled());
        });
        assert!(!Cancel::current().is_cancelled());
    }

    #[test]
    fn unit_a_panicking_scope_still_puts_the_earlier_flag_back() {
        let flag = Cancel::new();
        flag.cancel();
        let panicked = std::panic::catch_unwind(|| flag.scope(|| panic!("failure under test")));
        assert!(panicked.is_err());
        assert!(!Cancel::current().is_cancelled());
    }
}
