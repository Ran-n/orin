/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:43:34.726473
+ Revised: 	2026/12/27 03:43:34.726473
*/

//! What Orin says for itself: in the language in use on screen, in English in the log and in what
//! the test driver answers.
//!
//! One error is both logged and shown, so it can't hold its words: it knows how to say them.
//! Doesn't own: the words (`texts.rs`).

use crate::AttachError;
use orin_i18n::{Language, within};
use serde::{Serialize, Serializer};
use std::{fmt, sync::Arc};

/// Words shown on screen. `Display`, equality and `Serialize` are always the English ones;
/// [`Words::sentence`] says them in the language in use.
#[derive(Clone)]
pub struct Words(Arc<dyn Fn() -> String + Send + Sync>);

impl Words {
    /// The words `say` looks up, each time they are said.
    pub(crate) fn new<T: Into<String>>(say: impl Fn() -> T + Send + Sync + 'static) -> Self {
        Self(Arc::new(move || say().into()))
    }

    /// The words in the language in use.
    pub fn sentence(&self) -> String {
        (self.0)()
    }
}

impl fmt::Display for Words {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&within(Language::English, || self.sentence()))
    }
}

impl fmt::Debug for Words {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.to_string(), formatter)
    }
}

impl std::error::Error for Words {}

impl PartialEq for Words {
    fn eq(&self, other: &Self) -> bool {
        self.to_string() == other.to_string()
    }
}

impl Eq for Words {}

impl Serialize for Words {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// Words that aren't Orin's, such as what an agent's CLI reports: the same in every language.
impl From<String> for Words {
    fn from(text: String) -> Self {
        Self::new(move || text.clone())
    }
}

impl From<&str> for Words {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}

/// `error` in the language in use, as `{error}` says it in English; one that isn't Orin's own is
/// said as it is.
pub fn sentence(error: &anyhow::Error) -> String {
    if let Some(words) = error.downcast_ref::<Words>() {
        return words.sentence();
    }
    error
        .downcast_ref::<AttachError>()
        .map_or_else(|| error.to_string(), AttachError::sentence)
}

/// `error` in the language in use with what caused it, as `{error:#}` says it in English.
pub fn full_sentence(error: &anyhow::Error) -> String {
    let causes = error.chain().skip(1).map(|cause| format!(": {cause}"));
    std::iter::once(sentence(error)).chain(causes).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texts::{history, requests};
    use anyhow::Context;

    fn in_galician(error: &anyhow::Error) -> String {
        within(Language::Galician, || full_sentence(error))
    }

    #[test]
    fn unit_an_error_is_logged_in_english_and_said_in_the_language_in_use() {
        let refused = || -> anyhow::Result<()> { anyhow::bail!(Words::new(requests::busy)) };
        let missing = None::<()>.context(Words::new(requests::busy));
        for error in [refused().unwrap_err(), missing.unwrap_err()] {
            within(Language::Galician, || {
                assert_eq!(error.to_string(), sentence_in_english());
                assert_eq!(sentence(&error), requests::busy());
            });
            assert_eq!(sentence(&error), error.to_string());
        }
        let image = anyhow::Error::from(AttachError::TooBig);
        assert_eq!(in_galician(&image), "As imaxes poden ter como máximo 5 MB.");
        assert_eq!(sentence(&image), image.to_string());
    }

    fn sentence_in_english() -> &'static str {
        within(Language::English, requests::busy)
    }

    #[test]
    fn unit_the_cause_of_an_error_follows_it() {
        let broken = Err::<(), _>(std::io::Error::other("disk gone"));
        let error = broken.context(Words::new(history::unsaved)).unwrap_err();
        assert_eq!(full_sentence(&error), format!("{error:#}"));
        assert_eq!(
            in_galician(&error),
            "Non se puido gardar o historial de sesións: disk gone"
        );
        assert_eq!(in_galician(&anyhow::anyhow!("not ours")), "not ours");
    }

    #[test]
    fn unit_words_compare_and_are_stored_the_same_in_every_language() {
        let words = Words::new(requests::ended);
        within(Language::Galician, || {
            assert_eq!(words, Words::from("The agent session has ended."));
            let stored = serde_json::to_string(&words).unwrap();
            assert_eq!(stored, "\"The agent session has ended.\"");
            assert_eq!(format!("{words:?}"), stored);
        });
    }
}
