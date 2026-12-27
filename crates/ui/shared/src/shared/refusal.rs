/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:40:22.862088
+ Revised: 	2026/12/27 03:40:22.862088
*/

//! Why the worker pool didn't take a job: in English for the log, and as the sentence the error
//! banner says.

use crate::{sentence::Sentence, texts::errors as texts};
use orin_i18n::{Language, within};

/// Why a job wasn't taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The window is shutting down.
    Closing,
    /// The pool never started.
    NoWorkers,
    /// Its queue is full.
    Busy,
}

impl Refusal {
    pub fn sentence(self) -> Sentence {
        Sentence(match self {
            Self::Closing => texts::closing,
            Self::NoWorkers => texts::no_workers,
            Self::Busy => texts::busy,
        })
    }
}

/// For the log, which stays in English.
impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(within(Language::English, || self.sentence().text()))
    }
}
