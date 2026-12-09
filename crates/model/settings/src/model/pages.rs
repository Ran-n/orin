// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:48.127633
//+ Revised: 	2026/11/30 05:42:02.038129
// -----------------------------------------------------------------------------

//! The pages shown in place of the regions, and the sections of Settings.

use serde::{Deserialize, Serialize};

/// A full-window page shown in place of the regions.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    /// Recent projects and ways to start, like VS Code's Welcome page.
    Welcome,
    Settings(#[serde(deserialize_with = "super::lenient::known")] SettingsSection),
}

/// The sections of the Settings page.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SettingsSection {
    #[default]
    Appearance,
    Accounts,
    /// How Orin writes to agents, such as which files `@` offers.
    Agents,
    Layout,
    /// The keyboard shortcuts, each changeable.
    Keyboard,
    /// What Orin is, who makes it, its license and links, and where its log is.
    About,
    Updates,
}

impl SettingsSection {
    pub const ALL: [Self; 7] = [
        Self::Appearance,
        Self::Accounts,
        Self::Agents,
        Self::Layout,
        Self::Keyboard,
        Self::About,
        Self::Updates,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Appearance => "appearance",
            Self::Accounts => "accounts",
            Self::Agents => "agents",
            Self::Layout => "layout",
            Self::Keyboard => "keyboard",
            Self::About => "about",
            Self::Updates => "updates",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Accounts => "Accounts",
            Self::Agents => "Agents",
            Self::Layout => "Layout",
            Self::Keyboard => "Keyboard",
            Self::About => "About",
            Self::Updates => "Updates",
        }
    }
}
