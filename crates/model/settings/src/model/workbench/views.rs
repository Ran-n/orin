// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:17.315381
//+ Revised: 	2026/11/24 07:47:59.268111
// -----------------------------------------------------------------------------

//! The choices the Workbench offers beside the editor: which sidebar view shows, and whether
//! conversations sit in an agents column or in editor tabs.

use serde::{Deserialize, Serialize};

/// What the sidebar shows, picked in its … menu or with a shortcut.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SidebarView {
    #[default]
    Explorer,
    SourceControl,
    Agents,
}

impl SidebarView {
    pub const ALL: [Self; 3] = [Self::Explorer, Self::SourceControl, Self::Agents];

    pub fn key(self) -> &'static str {
        match self {
            Self::Explorer => "explorer",
            Self::SourceControl => "source_control",
            Self::Agents => "agents",
        }
    }
}

/// Where conversations go: an agents column, or tabs in the editor.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AgentsPlacement {
    #[default]
    Column,
    EditorTabs,
}

impl AgentsPlacement {
    pub fn key(self) -> &'static str {
        match self {
            Self::Column => "column",
            Self::EditorTabs => "editor_tabs",
        }
    }
}
