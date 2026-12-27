/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:19.504544
+ Revised: 	2026/12/27 04:09:19.504544
*/

//! Filling the diff, and what Orin itself writes in it, so that can be said again in another language.

use super::{ChangesView, Tracking};
use crate::texts::{changes, files};
use orin_i18n::within;
use std::path::PathBuf;

/// Orin's words at the start of the diff's text; what was read follows them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum DiffWords {
    #[default]
    None,
    /// The diff is being read.
    Loading,
    /// Outside Git, the file is shown as it is.
    AsItIs,
}

impl DiffWords {
    pub(super) fn text(self) -> String {
        match self {
            Self::None => String::new(),
            Self::Loading => files::loading().to_owned(),
            Self::AsItIs => format!("{}\n\n", changes::not_git()),
        }
    }
}

impl ChangesView {
    /// Show `text`, what was read of the file `of`, after Orin's own `words`.
    pub(super) fn show_diff(&mut self, of: Option<PathBuf>, words: DiffWords, text: &str) {
        self.diff_words = (words, orin_i18n::current());
        self.diff_of = of;
        self.fill_diff(format!("{}{text}", words.text()));
    }

    /// Say Orin's own words in the diff again when the language changed since they were said.
    pub(super) fn say_diff_again(&mut self) {
        let (words, language) = self.diff_words;
        if words == DiffWords::None || language == orin_i18n::current() {
            return;
        }
        let said = within(language, || words.text());
        let read = self.diff_text.get(said.len()..).unwrap_or_default();
        let text = format!("{}{read}", words.text());
        self.diff_words.1 = orin_i18n::current();
        self.fill_diff(text);
    }

    fn fill_diff(&mut self, text: String) {
        match self.tracking() {
            Tracking::Git => self.diff.show(text.as_str().into()),
            // The file as it is: a line of it that starts with `+` isn't an added one.
            Tracking::Untracked => self.diff.show_plain(text.as_str().into()),
        }
        self.diff_text = text;
    }
}
