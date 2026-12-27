/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:31.159760
+ Revised: 	2026/12/27 04:09:31.159760
*/

//! Why no project can be opened or closed now: in English for the log, and as the controls' tooltips
//! and the error banner say it.

use crate::texts::projects as texts;
use orin_i18n::{Language, within};
use orin_settings::MAX_OPEN_PROJECTS;

/// What keeps the open projects as they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// Orin is quitting.
    Closing,
    /// An open file has unsaved edits.
    Edited,
    /// A folder is still opening.
    Opening,
    AgentStarting,
    /// As many projects are open as fit.
    Full,
}

impl Blocked {
    /// What it is, in the language in use.
    pub fn text(self) -> String {
        match self {
            Self::Closing => texts::closing().to_owned(),
            Self::Edited => texts::edited().to_owned(),
            Self::Opening => texts::opening().to_owned(),
            Self::AgentStarting => texts::agent_starting().to_owned(),
            Self::Full => texts::full(MAX_OPEN_PROJECTS),
        }
    }
}

/// For the log, which stays in English.
impl std::fmt::Display for Blocked {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&within(Language::English, || self.text()))
    }
}

#[cfg(test)]
mod tests {
    use super::Blocked;
    use orin_i18n::{Language, within};

    #[test]
    fn unit_a_refusal_is_logged_in_english_and_said_in_the_language_in_use() {
        within(Language::Galician, || {
            let blocked = Blocked::Closing;
            assert_eq!(blocked.to_string(), "Orin is closing.");
            assert_eq!(blocked.text(), "Orin estase a pechar.");
        });
    }
}
