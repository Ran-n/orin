/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:16:19.763185
+ Revised: 	2026/12/27 03:54:40.808158
*/

//! The languages Orin speaks and the one in use, which is process-wide like the theme.
//!
//! The texts themselves live beside the code that shows them, in each crate's `texts` module, made
//! with [`texts!`]: every text has its languages side by side, so a missing one doesn't compile. Logs,
//! what the test driver answers and what is sent to an agent or matched in a program's output stay
//! in English and don't go through here. The flags are in `orin-ui-shared`
//! (`flag`), and the list that changes the language in `orin-ui-settings`.

pub mod check;
pub mod common;
mod texts;

use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    sync::atomic::{AtomicU8, Ordering},
};

/// A language Orin speaks.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum Language {
    /// Also used when the system asks for a language Orin doesn't have.
    #[default]
    #[serde(rename = "en")]
    English,
    #[serde(rename = "gl")]
    Galician,
}

/// The language in use, as its place in [`Language::ALL`].
static CURRENT: AtomicU8 = AtomicU8::new(0);

thread_local! {
    /// The language of this thread alone, for a test: others run beside it in the same process.
    static HERE: Cell<Option<Language>> = const { Cell::new(None) };
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Galician];

    /// Its ISO 639-1 code, as the settings file and the driver name it.
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Galician => "gl",
        }
    }

    /// Its name, in itself: how every list of languages shows it.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Galician => "Galego",
        }
    }

    /// The language of a tag such as `gl-ES`, if Orin speaks it.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_', '.']).next()?;
        let found = |language: &Self| language.code().eq_ignore_ascii_case(primary);
        Self::ALL.into_iter().find(found)
    }

    /// The first of the languages the system prefers that Orin speaks, or English.
    pub fn of_system() -> Self {
        first_spoken(sys_locale::get_locales())
    }
}

fn first_spoken(tags: impl IntoIterator<Item = String>) -> Language {
    let mut spoken = tags.into_iter().filter_map(|tag| Language::from_tag(&tag));
    spoken.next().unwrap_or_default()
}

/// The language texts are shown in now.
pub fn current() -> Language {
    if let Some(language) = HERE.get() {
        return language;
    }
    let index = usize::from(CURRENT.load(Ordering::Relaxed));
    Language::ALL.get(index).copied().unwrap_or_default()
}

/// Show every text in `language` from now on; what is on screen follows once it is drawn again.
/// In a test [`within`] a language, only that test's changes.
pub fn set_current(language: Language) {
    if HERE.get().is_some() {
        HERE.set(Some(language));
        return;
    }
    let index = Language::ALL.iter().position(|each| *each == language);
    let index = index.and_then(|index| u8::try_from(index).ok());
    CURRENT.store(index.unwrap_or_default(), Ordering::Relaxed);
}

/// Run `work` in `language` on this thread only, so tests beside it keep theirs.
pub fn within<T>(language: Language, work: impl FnOnce() -> T) -> T {
    /// Puts the language back even when `work` panics.
    struct Back(Option<Language>);
    impl Drop for Back {
        fn drop(&mut self) {
            HERE.set(self.0);
        }
    }
    let _back = Back(HERE.replace(Some(language)));
    work()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_a_tag_finds_its_language_whatever_its_case_and_region() {
        assert_eq!(Language::from_tag("gl-ES"), Some(Language::Galician));
        assert_eq!(Language::from_tag("GL"), Some(Language::Galician));
        assert_eq!(Language::from_tag("en_US.UTF-8"), Some(Language::English));
        assert_eq!(Language::from_tag("glx"), None);
        assert_eq!(Language::from_tag(""), None);
    }

    #[test]
    fn unit_the_first_language_orin_speaks_is_taken_and_english_otherwise() {
        let first = |tags: &[&str]| first_spoken(tags.iter().map(|tag| (*tag).to_owned()));
        assert_eq!(first(&["pt-PT", "gl-ES", "en-GB"]), Language::Galician);
        assert_eq!(first(&["fr-FR"]), Language::English);
        assert_eq!(first(&[]), Language::English);
    }

    #[test]
    fn unit_a_language_within_a_test_ends_with_it() {
        assert_eq!(current(), Language::English);
        within(Language::Galician, || {
            assert_eq!(current(), Language::Galician);
            within(Language::English, || {
                assert_eq!(current(), Language::English)
            });
            assert_eq!(current(), Language::Galician);
            set_current(Language::English);
            assert_eq!(current(), Language::English, "as if chosen in Settings");
        });
        set_current(Language::English);
        let failed = std::panic::catch_unwind(|| within(Language::Galician, || panic!("stop")));
        assert!(failed.is_err());
        assert_eq!(current(), Language::English);
    }

    #[test]
    fn unit_every_language_is_stored_by_its_code() {
        for language in Language::ALL {
            let stored = serde_json::to_string(&language).unwrap();
            assert_eq!(stored, format!("\"{}\"", language.code()));
            assert_eq!(serde_json::from_str::<Language>(&stored).unwrap(), language);
        }
    }
}
