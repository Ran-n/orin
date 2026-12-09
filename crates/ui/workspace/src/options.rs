/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 00:33:48.705168
+ Revised: 	2026/12/02 16:35:33.010107
*/

//! What the command line tells the window: the folder to open, the settings file, whether the UI
//! test driver runs it, the Orin it replaces, the file this run logs to, and whether a chat opens.

use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LaunchOptions {
    /// The folder to open, instead of the one open last time.
    pub project: Option<PathBuf>,
    /// The settings file to use, instead of the one in the configuration folder.
    pub settings: Option<PathBuf>,
    /// The UI test driver runs this window: it listens for the driver and stays off the screen.
    pub test_driver: bool,
    /// The Orin this one replaces after an update, waited for before its settings are read.
    pub after: Option<u32>,
    /// Where this run logs, which Settings › About offers to show; none when it has no log.
    pub log_path: Option<PathBuf>,
    /// Open a chat with Orin in a window of its own as soon as the window is up (`--chat`).
    pub chat: bool,
}
