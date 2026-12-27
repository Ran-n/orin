/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.228782
+ Revised: 	2026/12/27 04:09:30.228782
*/

//! Why the window never opened: in English for the log, and as the person reads it.

use crate::texts::launch as texts;
use orin_i18n::{Language, within};

/// Why the window never opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartFailure {
    /// The system names no folder for the settings, nor does the command line.
    NoConfigFolder,
    NoWindow,
}

impl StartFailure {
    /// What went wrong and what to do about it, in the language in use.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::NoConfigFolder => texts::no_config_folder(),
            Self::NoWindow => texts::no_window(),
        }
    }
}

/// For the log, which stays in English.
impl std::fmt::Display for StartFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(within(Language::English, || self.sentence()))
    }
}

#[cfg(test)]
mod tests {
    use super::StartFailure;
    use orin_i18n::{Language, within};

    #[test]
    fn unit_a_failed_start_is_logged_in_english_and_said_in_the_language_in_use() {
        within(Language::Galician, || {
            let failed = StartFailure::NoWindow;
            assert_eq!(
                failed.to_string(),
                "Orin could not open its window. Check your graphics driver and display session."
            );
            assert_eq!(
                failed.sentence(),
                "Orin non puido abrir a súa xanela. Comproba o controlador gráfico e a sesión de pantalla."
            );
        });
    }
}
