/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:40:22.604626
+ Revised: 	2026/12/27 03:40:22.604626
*/

//! A sentence that may be said in one language and taken back in another.
//!
//! The error banner holds words, as they were said. Whoever said them takes them back later, by when
//! the person may have chosen another language, so a part of the window keeps the [`Sentence`] it
//! said, which knows its words in every language, rather than the words.

use orin_i18n::{Language, within};

/// One of a crate's texts, by the function that looks it up. Two are the same when they say the same.
#[derive(Clone, Copy)]
pub struct Sentence(pub fn() -> &'static str);

impl Sentence {
    /// Its words in the language in use.
    pub fn text(self) -> &'static str {
        (self.0)()
    }
}

impl PartialEq for Sentence {
    fn eq(&self, other: &Self) -> bool {
        // By their words in one language: a function's address may be shared or repeated.
        within(Language::English, || self.text() == other.text())
    }
}

impl Eq for Sentence {}

impl std::fmt::Debug for Sentence {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let words = within(Language::English, || self.text());
        formatter.debug_tuple("Sentence").field(&words).finish()
    }
}

impl From<Sentence> for String {
    fn from(sentence: Sentence) -> Self {
        sentence.text().to_owned()
    }
}

/// What may have been said in the banner: the exact words, or a [`Sentence`] in any language.
pub trait Said {
    /// Whether `shown` is this.
    fn is(&self, shown: &str) -> bool;
}

impl Said for &str {
    fn is(&self, shown: &str) -> bool {
        *self == shown
    }
}

impl Said for Sentence {
    fn is(&self, shown: &str) -> bool {
        let mut languages = Language::ALL.into_iter();
        languages.any(|language| within(language, || self.text()) == shown)
    }
}

#[cfg(test)]
mod tests {
    use super::{Said, Sentence};
    use crate::texts::errors;
    use orin_i18n::{Language, within};

    #[test]
    fn unit_a_sentence_is_known_in_whatever_language_it_was_said() {
        let sentence = Sentence(errors::external_change);
        let said: String = within(Language::Galician, || sentence.into());
        assert_ne!(said, sentence.text());
        assert!(sentence.is(&said) && sentence.is(sentence.text()));
        assert!(!sentence.is(errors::changing()));
        assert_eq!(sentence, Sentence(errors::external_change));
        assert_ne!(sentence, Sentence(errors::changing));
    }
}
