/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:17:17.437264
+ Revised: 	2026/12/02 16:35:21.671866
*/

//! Command-line options shared by the desktop app and its test driver.

use orin_update::install::AFTER_OPTION;
use std::{ffi::OsString, path::PathBuf};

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
    pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Self, &'static str> {
        let mut options = Self::default();
        let mut arguments = arguments.into_iter();
        while let Some(argument) = arguments.next() {
            match argument.to_str() {
                Some("--project") => options.project = Some(next_path(&mut arguments)?),
                Some("--settings") => options.settings = Some(next_path(&mut arguments)?),
                // Older versions pass it to the one they install: never remove it.
                Some(AFTER_OPTION) => options.after = Some(next_process(&mut arguments)?),
                Some("--test-driver") => options.test_driver = true,
                Some("--chat") => options.chat = ChatAtStart::Open,
                Some("--help" | "-h") => options.help = true,
                Some("--version" | "-V") => options.version = true,
                _ => return Err("Unknown option. Run orin --help to see available options."),
            }
        }
        if options.test_driver && options.settings.is_none() {
            return Err("The test driver needs an isolated --settings path.");
        }
        Ok(options)
    }
}

fn next_path(arguments: &mut impl Iterator<Item = OsString>) -> Result<PathBuf, &'static str> {
    arguments
        .next()
        .filter(|value| !value.is_empty() && !value.to_string_lossy().starts_with("--"))
        .map(PathBuf::from)
        .ok_or("This option needs a file or folder path.")
}

fn next_process(arguments: &mut impl Iterator<Item = OsString>) -> Result<u32, &'static str> {
    arguments
        .next()
        .and_then(|value| value.to_str()?.parse().ok())
        .ok_or("This option needs a process number.")
}

pub const HELP: &str = "Orin — From intention to creation.\n\nUsage: orin [--project PATH] [--settings FILE] [--chat]\n\n  --project PATH   Open a project folder\n  --settings FILE  Use a workspace settings file\n  --chat           Open a chat with Orin in its own window\n  --help           Show this help\n  --version        Show the application version\n";
