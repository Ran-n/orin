// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:20.434047
//+ Revised: 	2026/11/24 07:47:57.595051
// -----------------------------------------------------------------------------

//! The regions a layout places, their width limits, and the choices that belong to one region.

use serde::{Deserialize, Serialize};

/// A region of the window that can be placed, resized and reordered.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum RegionId {
    Agents,
    Conversation,
    Review,
    /// The open documents, a tab each, apart from the review's file listing; placed only while
    /// one is open.
    Documents,
    Terminal,
    /// Workbench's sidebar view: Explorer, Source Control or Agents.
    Sidebar,
    /// Workbench's editor groups.
    Editor,
    /// Mission control's grid of agent tiles.
    Tiles,
}

impl RegionId {
    /// Every region any layout places.
    pub const ALL: [Self; 8] = [
        Self::Agents,
        Self::Conversation,
        Self::Review,
        Self::Documents,
        Self::Terminal,
        Self::Sidebar,
        Self::Editor,
        Self::Tiles,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Agents => "agents",
            Self::Conversation => "conversation",
            Self::Review => "review",
            Self::Documents => "documents",
            Self::Terminal => "terminal",
            Self::Sidebar => "sidebar",
            Self::Editor => "editor",
            Self::Tiles => "tiles",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Agents => "Agents",
            Self::Conversation => "Conversation",
            Self::Review => "Review",
            Self::Documents => "Documents",
            Self::Terminal => "Terminal",
            Self::Sidebar => "Sidebar",
            Self::Editor => "Editor",
            Self::Tiles => "All agents",
        }
    }

    /// Default, narrowest and widest width, as Supervisor places them (a layout may differ, see
    /// `Arrangement::limits`). The conversation, editor and tiles take what is left, so their default
    /// and widest are unused.
    pub fn limits(self) -> WidthLimits {
        let (default, min, max) = match self {
            Self::Agents => (236.0, 180.0, 400.0),
            Self::Conversation => (420.0, 420.0, f32::MAX),
            Self::Review => (360.0, 240.0, 900.0),
            Self::Documents => (480.0, 240.0, 1_600.0),
            Self::Terminal => (280.0, 200.0, 800.0),
            Self::Sidebar => (240.0, 180.0, 480.0),
            Self::Editor => (360.0, 360.0, f32::MAX),
            Self::Tiles => (640.0, 320.0, f32::MAX),
        };
        WidthLimits { default, min, max }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidthLimits {
    pub default: f32,
    pub min: f32,
    pub max: f32,
}

/// Where the terminal sits: a drawer under the conversation and review, or a column of its own.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TerminalDock {
    #[default]
    Bottom,
    Column,
}

impl TerminalDock {
    /// The name saved in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Column => "column",
        }
    }
}

/// The review region's open tab: the selected agent's changes or the project's files.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReviewTab {
    Changes,
    /// A file saved while documents were the review's tabs ("file") opens on Files.
    #[default]
    #[serde(alias = "file")]
    Files,
}

impl ReviewTab {
    /// The name saved in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Changes => "changes",
            Self::Files => "files",
        }
    }
}

/// A side region's width and whether it is shown.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Region {
    pub width: f32,
    pub visible: bool,
}

/// What a file that names a region without saying everything about it gets: shown, at a width
/// that normalizing replaces with the region's own default.
impl Default for Region {
    fn default() -> Self {
        Self {
            width: f32::NAN,
            visible: true,
        }
    }
}

impl Region {
    pub(super) fn default_for(id: RegionId) -> Self {
        Self::shown(id.limits())
    }

    /// Shown, at `limits`' default width.
    pub(super) fn shown(limits: WidthLimits) -> Self {
        Self {
            width: limits.default,
            visible: true,
        }
    }
}
