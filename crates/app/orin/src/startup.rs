/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:17:17.437264
+ Revised: 	2026/12/27 04:09:31.481432
*/

//! Command-line options shared by the desktop app and its test driver.

use crate::{failure::Failure, texts::startup as texts};
use orin_i18n::{Language, within};
use orin_update::install::AFTER_OPTION;
use std::{ffi::OsString, path::PathBuf};

/// The option of a run that tests drive.
const TEST_DRIVER: &str = "--test-driver";

/// Say what goes wrong from here on in the system's language; the settings, read later, may name
/// another. A test's run stays in English, whatever its computer speaks, even when its options are
/// wrong: that is why they are looked through before they are parsed.
pub fn speak_as_the_system(arguments: &[OsString]) {
    if !arguments.iter().any(|argument| argument == TEST_DRIVER) {
        orin_i18n::set_current(Language::of_system());
    }
}

/// Why the command line can't be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadOption {
    Unknown,
    DriverWithoutSettings,
    /// The option before it needs a path.
    NoPath,
    NoProcess,
}

impl BadOption {
    /// What is wrong, in the language in use.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::Unknown => texts::unknown_option(),
            Self::DriverWithoutSettings => texts::driver_without_settings(),
            Self::NoPath => texts::no_path(),
            Self::NoProcess => texts::no_process(),
        }
    }
}

/// For the log, which stays in English.
impl std::fmt::Display for BadOption {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(within(Language::English, || self.sentence()))
    }
}

impl From<BadOption> for Failure {
    fn from(option: BadOption) -> Self {
        Self {
            logged: option.to_string(),
            shown: option.sentence().to_owned(),
        }
    }
}

/// Whether `--chat` asked for a chat window as Orin starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatAtStart {
    #[default]
    None,
    Open,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub project: Option<PathBuf>,
    pub settings: Option<PathBuf>,
    pub test_driver: bool,
    /// The Orin this one replaces after an update, which has to end first; not for people to use.
    pub after: Option<u32>,
    /// Whether a chat with Orin opens in a window of its own, with or without a project.
    pub chat: ChatAtStart,
    pub help: bool,
    pub version: bool,
}

impl Options {
    pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Self, BadOption> {
        let mut options = Self::default();
        let mut arguments = arguments.into_iter();
        while let Some(argument) = arguments.next() {
            match argument.to_str() {
                Some("--project") => options.project = Some(next_path(&mut arguments)?),
                Some("--settings") => options.settings = Some(next_path(&mut arguments)?),
                // Older versions pass it to the one they install: never remove it.
                Some(AFTER_OPTION) => options.after = Some(next_process(&mut arguments)?),
                Some(TEST_DRIVER) => options.test_driver = true,
                Some("--chat") => options.chat = ChatAtStart::Open,
                Some("--help" | "-h") => options.help = true,
                Some("--version" | "-V") => options.version = true,
                _ => return Err(BadOption::Unknown),
            }
        }
        if options.test_driver && options.settings.is_none() {
            return Err(BadOption::DriverWithoutSettings);
        }
        Ok(options)
    }
}

fn next_path(arguments: &mut impl Iterator<Item = OsString>) -> Result<PathBuf, BadOption> {
    arguments
        .next()
        .filter(|value| !value.is_empty() && !value.to_string_lossy().starts_with("--"))
        .map(PathBuf::from)
        .ok_or(BadOption::NoPath)
}

fn next_process(arguments: &mut impl Iterator<Item = OsString>) -> Result<u32, BadOption> {
    arguments
        .next()
        .and_then(|value| value.to_str()?.parse().ok())
        .ok_or(BadOption::NoProcess)
}

pub const HELP: &str = "Orin — From intention to creation.\n\nUsage: orin [--project PATH] [--settings FILE] [--chat]\n\n  --project PATH   Open a project folder\n  --settings FILE  Use a workspace settings file\n  --chat           Open a chat with Orin in its own window\n  --help           Show this help\n  --version        Show the application version\n";

#[cfg(test)]
mod tests {
    use super::{BadOption, Failure, Options};
    use orin_i18n::{Language, within};

    #[test]
    fn unit_a_bad_option_is_logged_in_english_and_said_in_the_language_in_use() {
        within(Language::Galician, || {
            let wrong = Options::parse(["--unknown".into()]).unwrap_err();
            assert_eq!(wrong, BadOption::Unknown);
            let failure = Failure::from(wrong);
            assert_eq!(
                failure.logged,
                "Unknown option. Run orin --help to see available options."
            );
            assert_eq!(
                failure.shown,
                "Opción descoñecida. Executa orin --help para ver as opcións dispoñibles."
            );
        });
    }
}
